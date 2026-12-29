//! Canvas rendering.

use crate::{
    FileFormat, Options, Result, World,
    canvas::*,
    gpu::*,
    preview::{self, Action},
    progress::Progress,
    settings::{self, Commit},
    svg::Svg,
    video::Video,
    watch::Watcher,
    window::PreviewWindow,
};
use palette::{
    encoding::{FromLinear, Srgb},
    stimulus::IntoStimulus,
};
use png::{BitDepth, ColorType, Encoder, PixelDimensions, SrgbRenderingIntent, Unit};
use rand_chacha::ChaCha20Rng;
use rayon::prelude::*;
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

/// The context of the current render frame.
#[derive(Debug)]
pub struct Context<'a> {
    /// A random number generator. This is shared between frames.
    ///
    /// To branch the rng, keep a clone.
    pub rng: &'a mut ChaCha20Rng,
    /// The world in which painting takes place.
    pub world: World,
    /// The current frame in the composition.
    pub frame: usize,
    /// The elapsed time in the composition.
    pub time: Duration,
}

pub struct RenderReport {
    /// Whether the user explicitly quit.
    pub explicit_quit: bool,
    /// Why the painting has to be set up again. Empty if it does not.
    pub rebuild: Vec<Action>,
}

#[allow(
    clippy::large_enum_variant,
    reason = "there is one per run, so its size does not matter"
)]
pub enum RenderStrategy<F> {
    Screen {
        window: PreviewWindow,
        frame_time: Duration,
        /// Has the size of the picture in the window, or of the output with `keep_paint`.
        sheet: Sheet,
    },
    File {
        output_path: F,
        /// SVG files need none.
        sheet: Option<Sheet>,
    },
}

/// Converts a painted pixel to sRGB, with the bits per channel of the type `T`.
///
/// Blending leaves colors multiplied by their opacity, while PNG stores them without it. Opacity is
/// not a color, so it stays linear. Shaders can produce NaN, which becomes 0.
pub fn encode_pixel<T>([red, green, blue, alpha]: [f32; 4]) -> [T; 4]
where
    f32: IntoStimulus<T>,
{
    let limit = |v: f32| if v.is_nan() { 0. } else { v.clamp(0., 1.) };
    let alpha = limit(alpha);
    let encode = |channel: f32| -> T {
        let color = if alpha == 0. { 0. } else { channel / alpha };
        let encoded: f32 = Srgb::from_linear(limit(color));
        encoded.into_stimulus()
    };
    [
        encode(red),
        encode(green),
        encode(blue),
        alpha.into_stimulus(),
    ]
}

/// PNG files store pixels per meter.
fn pixel_dimensions(dpi: f64) -> PixelDimensions {
    let pixels = (dpi / 0.0254).round() as u32;
    PixelDimensions {
        xppu: pixels,
        yppu: pixels,
        unit: Unit::Meter,
    }
}

/// Returns how long to wait before the next frame, and moves `next_frame` on by one frame.
///
/// If painting took longer than a frame, there is no wait, and the lost time is not caught up.
fn wait_for_frame(next_frame: &mut Instant, now: Instant, frame_time: Duration) -> Duration {
    let wait = next_frame.saturating_duration_since(now);
    *next_frame = now + wait + frame_time;
    wait
}

/// How long to wait before the sliders are shown again.
const PANEL_TIME: Duration = Duration::from_millis(33);

/// A render gate renders frames.
pub struct Renderer<'a, F> {
    pub strategy: &'a mut RenderStrategy<F>,
    pub gpu: &'a Gpu,
    pub options: Options,
    /// How many frames to render after the delay. The options say what the painting knows.
    pub frames: Option<usize>,
    pub commit: Option<&'a Commit>,
    pub progress: &'a mut Progress,
    pub svg: &'a mut Svg,
    /// Gets the frames instead of the output path.
    pub video: &'a mut Option<Video>,
    pub watcher: Option<&'a Watcher>,
    /// The parameters of the painting as options for the command line.
    pub parameters: String,
    pub rng: &'a mut ChaCha20Rng,
    pub output_width: u32,
    pub output_height: u32,
}

impl<F: Fn(usize, u64) -> PathBuf> Renderer<'_, F> {
    /// Render all of the frames for the composition. This will not return until until all frames of
    /// the composition have been rendered.
    pub fn render_frames(
        &mut self,
        mut f: impl FnMut(Context, &mut Canvas),
    ) -> Result<RenderReport> {
        let default_shader = self.gpu.default_shader();
        let gradient_shader = self.gpu.gradient_shader();

        let mut next_frame = None;
        let mut shown: Option<(usize, Canvas)> = None;
        let end_frame = self.frames.map(|f| f + self.options.delay);
        for frame in std::iter::successors(Some(0), move |last| {
            if let Some(end_frame) = end_frame {
                if *last < end_frame {
                    Some(last + 1)
                } else {
                    None
                }
            } else {
                Some(last + 1)
            }
        }) {
            let start = Instant::now();
            let mut canvas = Canvas::new(
                default_shader.clone(),
                gradient_shader.clone(),
                self.options.world.scale,
            );
            f(
                Context {
                    rng: self.rng,
                    world: self.options.world,
                    frame,
                    time: Duration::from_secs_f32(
                        frame as f32 / self.options.world.framerate as f32,
                    ),
                },
                &mut canvas,
            );

            // Until the new frame is drawn, the window shows the one before, and keys are meant for
            // that one. If there was hardly any time to press one, this can wait.
            if let Some((frame, canvas)) = &shown
                && start.elapsed() > Duration::from_millis(20)
            {
                let actions = self.read_actions(Duration::ZERO);
                if let Some(report) = self.react(actions, *frame, canvas, &mut next_frame)? {
                    return Ok(report);
                }
            }

            self.render_frame(self.options.world.seed, frame, &canvas)?;

            let actions = self.wait(&mut next_frame)?;
            if let Some(report) = self.react(actions, frame, &canvas, &mut next_frame)? {
                return Ok(report);
            }
            shown = Some((frame, canvas));
        }

        Ok(RenderReport {
            explicit_quit: false,
            rebuild: vec![],
        })
    }

    /// Does what the person asked for while this frame was in the window. Returns a report if the
    /// painting has to end or to be set up again.
    fn react(
        &mut self,
        mut actions: Vec<Action>,
        frame: usize,
        canvas: &Canvas,
        next_frame: &mut Option<Instant>,
    ) -> Result<Option<RenderReport>> {
        let mut paused = false;
        loop {
            if actions.contains(&Action::Save) {
                // The preview goes on if the folder is read-only or the picture is too large.
                match self.save_preview(frame, canvas) {
                    Ok(file) => preview::tell(&format!("saved {}", file.display())),
                    Err(e) => eprintln!("could not save the picture: {}", e),
                }
            }
            if actions.contains(&Action::Quit) {
                return Ok(Some(RenderReport {
                    explicit_quit: true,
                    rebuild: vec![],
                }));
            }
            let (pauses, rebuild): (Vec<_>, Vec<_>) = actions
                .into_iter()
                .filter(|action| *action != Action::Save)
                .partition(|action| *action == Action::Pause);
            if !rebuild.is_empty() {
                return Ok(Some(RenderReport {
                    explicit_quit: false,
                    rebuild,
                }));
            }
            if pauses.len() % 2 == 1 {
                paused = !paused;
                if let RenderStrategy::Screen { window, .. } = &*self.strategy {
                    window.show_seed(self.options.world.seed, paused);
                }
            }
            if !paused {
                return Ok(None);
            }

            actions = self.wait(next_frame)?;
            if self.follow_window() {
                self.paint(canvas, true)?;
            }
            // Other windows may have covered this one.
            self.show()?;
        }
    }

    /// Waits until it is time for the next frame of the preview. Returns what the person asked for in
    /// this time.
    fn wait(&mut self, next_frame: &mut Option<Instant>) -> Result<Vec<Action>> {
        let RenderStrategy::Screen { frame_time, .. } = &*self.strategy else {
            return Ok(vec![]);
        };
        let now = Instant::now();
        let next_frame = next_frame.get_or_insert(now + *frame_time);
        let wait = wait_for_frame(next_frame, now, *frame_time);
        let end = now + wait;
        let mut actions = vec![];
        loop {
            // Sliders move smoothly, even if a painting has few frames. Short waits take longer than
            // they should on macOS, so there are none.
            let left = end.saturating_duration_since(Instant::now());
            let has_panel = matches!(
                &*self.strategy,
                RenderStrategy::Screen { window, .. } if window.has_panel()
            );
            let is_last = !has_panel || left < 2 * PANEL_TIME;
            actions.extend(self.read_actions(if is_last { left } else { PANEL_TIME }));
            if is_last || actions.contains(&Action::Change) {
                return Ok(actions);
            }
            if matches!(
                &*self.strategy,
                RenderStrategy::Screen { window, .. } if window.has_old_panel()
            ) {
                self.show()?;
            }
        }
    }

    /// Shows the last painted frame in the window, if there is one.
    fn show(&mut self) -> Result<()> {
        match self.strategy {
            RenderStrategy::Screen { window, sheet, .. } => {
                window.show(sheet, (self.output_width, self.output_height))
            }
            RenderStrategy::File { .. } => Ok(()),
        }
    }

    /// Saves the frame in the window as it would be exported, and returns the file.
    fn save_preview(&mut self, frame: usize, canvas: &Canvas) -> Result<PathBuf> {
        let output = (self.output_width, self.output_height);
        let content = if self.options.format == FileFormat::Svg {
            if !self.options.keep_paint {
                self.svg.clear();
                self.svg.add(canvas.elements(), self.gpu)?;
            }
            self.encode_svg(frame)?
        } else if self.options.keep_paint {
            // The canvas has only the paint of this frame, but the sheet has the size of the output.
            let sheet = self.sheet().filter(|sheet| sheet.size() == output);
            let Some(sheet) = sheet else {
                anyhow::bail!("the picture is too large for the graphics card");
            };
            self.encode(sheet, frame)?
        } else {
            let sheet = self
                .gpu
                .build_sheet(output.0, output.1, Passes::FILE, false)?;
            self.gpu.paint(output, canvas.elements(), &sheet, true)?;
            self.encode(&sheet, frame)?
        };
        let folder = std::env::current_dir()?;
        let seed = self.options.world.seed;
        let extension = match self.options.format {
            FileFormat::Svg => "svg",
            // A single frame is no video.
            _ => "png",
        };
        let file = preview::write_new_file(&folder, seed, frame, extension, &content)?;
        Ok(file)
    }

    /// Returns the collected paths as an SVG file.
    fn encode_svg(&self, frame: usize) -> Result<Vec<u8>> {
        let texts = settings::describe(&self.options, frame, self.commit, &self.parameters);
        Ok(self.svg.file(&texts)?.into_bytes())
    }

    /// Returns a painted sheet as a PNG file.
    fn encode(&self, sheet: &Sheet, frame: usize) -> Result<Vec<u8>> {
        let depth = if self.options.bits == 16 {
            BitDepth::Sixteen
        } else {
            BitDepth::Eight
        };
        let mut pixels: Vec<u8> = vec![];
        self.gpu.read(sheet, |part| {
            let part = part.par_iter().copied();
            if depth == BitDepth::Sixteen {
                // PNG stores the high byte first.
                let bytes = |p| encode_pixel(p).into_iter().flat_map(u16::to_be_bytes);
                pixels.par_extend(part.flat_map_iter(bytes));
            } else {
                pixels.par_extend(part.flat_map_iter(encode_pixel::<u8>));
            }
        })?;
        let mut png = vec![];
        let mut encoder = Encoder::new(&mut png, sheet.size().0, sheet.size().1);
        encoder.set_color(ColorType::Rgba);
        encoder.set_depth(depth);
        // Some programs take files with 16 bits as linear light if they do not say what they hold.
        encoder.set_source_srgb(SrgbRenderingIntent::Perceptual);
        encoder.set_pixel_dims(self.options.dpi.map(pixel_dimensions));
        for (name, text) in settings::describe(&self.options, frame, self.commit, &self.parameters)
        {
            // The names of parameters can have any letters, but the simple kind of text cannot.
            if text.chars().all(|letter| letter <= '\u{ff}') {
                encoder.add_text_chunk(name.to_string(), text)?;
            } else {
                encoder.add_itxt_chunk(name.to_string(), text)?;
            }
        }
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&pixels)?;
        writer.finish()?;
        Ok(png)
    }

    fn add_to_video(&mut self) -> Result<()> {
        let mut pixels: Vec<u8> = vec![];
        if let Some(sheet) = self.sheet() {
            self.gpu.read(sheet, |part| {
                // Videos are not transparent. As in the preview, there is black behind the paint.
                let encode = |[red, green, blue, _]: [f32; 4]| {
                    let [red, green, blue, _] = encode_pixel::<u8>([red, green, blue, 1.]);
                    [red, green, blue]
                };
                pixels.par_extend(part.par_iter().copied().flat_map_iter(encode));
            })?;
        }
        match self.video {
            Some(video) => video.add(&pixels),
            None => Ok(()),
        }
    }

    /// Returns what the person asked for since the last call, and in the time to wait.
    fn read_actions(&mut self, wait: Duration) -> Vec<Action> {
        match self.strategy {
            RenderStrategy::Screen { window, .. } => {
                let mut actions = window.read_actions(wait);
                if self.watcher.is_some_and(Watcher::is_ready) {
                    actions.push(Action::Replace);
                }
                actions
            }
            RenderStrategy::File { .. } => vec![],
        }
    }

    /// What is painted on.
    fn sheet(&self) -> Option<&Sheet> {
        match &*self.strategy {
            RenderStrategy::Screen { sheet, .. } => Some(sheet),
            RenderStrategy::File { sheet, .. } => sheet.as_ref(),
        }
    }

    /// Paints on top of what is there, or on an empty sheet with `clear`.
    fn paint(&self, canvas: &Canvas, clear: bool) -> Result<()> {
        let output = (self.output_width, self.output_height);
        match self.sheet() {
            Some(sheet) => self.gpu.paint(output, canvas.elements(), sheet, clear),
            None => Ok(()),
        }
    }

    /// Gives the preview the size of the window. Returns whether a person has resized it, so that
    /// the frame has to be painted again.
    fn follow_window(&mut self) -> bool {
        // Older paint would be lost, so it is only scaled.
        if self.options.keep_paint {
            return false;
        }
        let output = (self.output_width, self.output_height);
        if let RenderStrategy::Screen { sheet, window, .. } = self.strategy {
            let (width, height) = preview::fit(output, window.size());
            // Without a new sheet, the old one is scaled.
            if sheet.size() != (width, height)
                && let Ok(new) = self.gpu.build_sheet(width, height, Passes::PREVIEW, false)
            {
                *sheet = new;
                return true;
            }
        }
        false
    }

    fn render_frame(
        &mut self,
        current_seed: u64,
        frame_number: usize,
        canvas: &Canvas,
    ) -> Result<()> {
        canvas.check()?;
        self.follow_window();

        // Every seed starts with frame 0, so its paint never mixes with that of another seed.
        let clear = frame_number == 0 || !self.options.keep_paint;
        self.paint(canvas, clear)?;
        // The preview needs the paths only when a frame is saved, or if older ones are kept.
        let is_file = matches!(&*self.strategy, RenderStrategy::File { .. });
        if self.options.format == FileFormat::Svg && (is_file || self.options.keep_paint) {
            if clear {
                self.svg.clear();
            }
            self.svg.add(canvas.elements(), self.gpu)?;
        }

        if let RenderStrategy::File { output_path, .. } = &*self.strategy
            && frame_number > self.options.delay
        {
            if self.video.is_some() {
                self.add_to_video()?;
            } else {
                let file = output_path(frame_number, current_seed);
                let content = match self.sheet() {
                    Some(sheet) => self.encode(sheet, frame_number)?,
                    None => self.encode_svg(frame_number)?,
                };
                std::fs::write(&file, content)
                    .map_err(|e| anyhow::anyhow!("could not save {}: {}", file.display(), e))?;
            }
            self.progress.finish_one();
        } else if let RenderStrategy::File { .. } = &*self.strategy {
            self.progress.skip(frame_number, self.options.delay);
        }
        self.show()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn colors_are_saved_without_their_opacity() {
        assert_eq!(
            encode_pixel::<u8>([0.5, 0.5, 0.5, 0.5]),
            [255, 255, 255, 128]
        );
        assert_eq!(encode_pixel::<u8>([1., 0., 0., 1.]), [255, 0, 0, 255]);
        assert_eq!(encode_pixel::<u8>([0., 0., 0., 0.]), [0, 0, 0, 0]);
    }

    #[test]
    fn invalid_colors_from_shaders_are_saved() {
        let (nan, inf) = (f32::NAN, f32::INFINITY);
        assert_eq!(encode_pixel::<u8>([nan, 1., inf, 1.]), [0, 255, 255, 255]);
        assert_eq!(encode_pixel::<u8>([1., 1., 1., nan]), [0, 0, 0, 0]);
        assert_eq!(encode_pixel::<u8>([nan, nan, nan, nan]), [0, 0, 0, 0]);
    }

    #[test]
    fn waiting_makes_up_for_the_time_of_painting() {
        let ms = Duration::from_millis;
        let start = Instant::now();
        let mut next_frame = start + ms(40);

        // Painting took 15 ms, then 30 ms.
        assert_eq!(
            wait_for_frame(&mut next_frame, start + ms(15), ms(40)),
            ms(25)
        );
        assert_eq!(
            wait_for_frame(&mut next_frame, start + ms(70), ms(40)),
            ms(10)
        );
        // Painting took too long: no wait, and the next frame gets its full time.
        assert_eq!(
            wait_for_frame(&mut next_frame, start + ms(200), ms(40)),
            ms(0)
        );
        assert_eq!(
            wait_for_frame(&mut next_frame, start + ms(210), ms(40)),
            ms(30)
        );
    }
}
