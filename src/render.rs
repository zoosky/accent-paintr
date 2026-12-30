//! Canvas rendering.

use crate::{
    Context, FileFormat, Options, Result, World,
    canvas::*,
    gpu::*,
    parameters::Controls,
    prelude::ChaCha20Rng,
    preview::{self, Action},
    progress::Progress,
    settings::{self, Commit},
    video::Video,
    watch::Watcher,
    window::PreviewWindow,
};
use accent_paintr_core::{
    encode::{add_text, encode_pixel},
    pixels,
    svg::Svg,
};
use png::{BitDepth, ColorType, Encoder, PixelDimensions, SrgbRenderingIntent, Unit};
use rayon::prelude::*;
use std::{
    cell::RefCell,
    path::PathBuf,
    time::{Duration, Instant},
};
use wgpu::TextureView;

pub struct RenderReport {
    /// Whether the user explicitly quit.
    pub explicit_quit: bool,
    /// Why the painting has to be set up again. Empty if it does not.
    pub rebuild: Vec<Action>,
}

/// Shows the frame as in a web page. The core paints it then, as it paints JPEG files.
pub struct WebColors {
    pub is_on: bool,
    /// The last painted frame.
    picture: Option<TextureView>,
    /// Whether the terminal has said that shaders are missing.
    had_warning: bool,
}

impl WebColors {
    pub fn new(is_on: bool) -> Self {
        Self {
            is_on,
            picture: None,
            had_warning: false,
        }
    }

    /// Returns what the window shows.
    pub fn shown(&self, sheet: &Sheet) -> TextureView {
        self.picture.clone().unwrap_or_else(|| sheet.picture())
    }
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
        web: WebColors,
    },
    File {
        output_path: F,
        /// SVG files need none.
        sheet: Option<Sheet>,
    },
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

/// Paints as for a JPEG file, with white where nothing is painted.
fn paint_web(
    gpu: &Gpu,
    world: World,
    canvas: &Canvas,
    (width, height): (u32, u32),
) -> Result<TextureView> {
    let painted = pixels::paint(&world, canvas.elements(), width, height)?;
    let colors: Vec<_> = painted
        .pixels()
        .par_iter()
        .map(|pixel| {
            let [red, green, blue] = pixels::on_white(*pixel);
            [red, green, blue, u8::MAX]
        })
        .collect();
    gpu.build_picture((width, height), &colors)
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
    /// The current values of the sliders, which can be newer than the frame.
    pub controls: &'a RefCell<Controls>,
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
        let world = World::from(self.options.world);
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
            let mut canvas = Canvas::new(world.scale);
            f(Context::new(world, frame, self.rng), &mut canvas);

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
            if actions.contains(&Action::Copy)
                && let RenderStrategy::Screen { window, .. } = self.strategy
            {
                let world = World::from(self.options.world);
                let recipe = self.controls.borrow().recipe(&world);
                window.copy(&recipe);
                preview::tell(&format!("copied this recipe:\n\n{}", recipe));
            }
            if actions.contains(&Action::Quit) {
                return Ok(Some(RenderReport {
                    explicit_quit: true,
                    rebuild: vec![],
                }));
            }
            let switches = actions.iter().filter(|a| **a == Action::WebColors).count();
            let is_switched = switches % 2 == 1 && self.switch_web_colors();
            let (pauses, rebuild): (Vec<_>, Vec<_>) = actions
                .into_iter()
                .filter(|action| ![Action::Save, Action::WebColors, Action::Copy].contains(action))
                .partition(|action| *action == Action::Pause);
            if !rebuild.is_empty() {
                return Ok(Some(RenderReport {
                    explicit_quit: false,
                    rebuild,
                }));
            }
            if pauses.len() % 2 == 1 {
                paused = !paused;
            }
            if is_switched {
                self.paint(canvas, true)?;
                self.show()?;
            }
            if let RenderStrategy::Screen { window, web, .. } = &*self.strategy
                && (is_switched || pauses.len() % 2 == 1)
            {
                window.show_seed(self.options.world.seed, web.is_on, paused);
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

    /// Switches between the colors of the web and those of the saved picture. Returns whether it did.
    fn switch_web_colors(&mut self) -> bool {
        let RenderStrategy::Screen { web, .. } = self.strategy else {
            return false;
        };
        if self.options.keep_paint {
            // The canvas has only the paint of this frame.
            preview::tell("the colors of the web do not work with --keep-paint");
            return false;
        }
        web.is_on = !web.is_on;
        preview::tell(match web.is_on {
            true => "showing web colors, as in SVG files and web pages",
            false => "showing print colors, as in PNG files",
        });
        true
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
            RenderStrategy::Screen {
                window, sheet, web, ..
            } => window.show(&web.shown(sheet), (self.output_width, self.output_height)),
            RenderStrategy::File { .. } => Ok(()),
        }
    }

    /// Saves the frame in the window as it would be exported, and returns the file.
    fn save_preview(&mut self, frame: usize, canvas: &Canvas) -> Result<PathBuf> {
        let output = (self.output_width, self.output_height);
        let content = if self.options.format == FileFormat::Svg {
            if !self.options.keep_paint {
                self.svg.clear();
                self.add_to_svg(canvas)?;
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
            self.gpu.paint(output, canvas, &sheet, true)?;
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

    /// Collects the paths. Warns once if a custom shader gets lost.
    fn add_to_svg(&mut self, canvas: &Canvas) -> Result<()> {
        let had_warning = self.svg.has_lost_shader();
        self.svg.add(canvas.elements())?;
        if self.svg.has_lost_shader() && !had_warning {
            eprintln!(
                "SVG files cannot have custom shaders. The paths get their plain color instead."
            );
        }
        Ok(())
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
            add_text(&mut encoder, name, &text)?;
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
    fn paint(&mut self, canvas: &Canvas, clear: bool) -> Result<()> {
        let output = (self.output_width, self.output_height);
        if let RenderStrategy::Screen {
            window, sheet, web, ..
        } = self.strategy
        {
            web.picture = None;
            if web.is_on {
                let world = World::from(self.options.world);
                match paint_web(self.gpu, world, canvas, sheet.size()) {
                    Ok(picture) => {
                        web.picture = Some(picture);
                        let has_shader = canvas.elements().iter().any(|e| e.has_shader());
                        if has_shader && !web.had_warning {
                            web.had_warning = true;
                            eprintln!(
                                "Web pages cannot have custom shaders. The paths show their plain \
                                 color instead."
                            );
                        }
                        return Ok(());
                    }
                    // The graphics card may still be able to paint it.
                    Err(e) => {
                        web.is_on = false;
                        window.show_seed(self.options.world.seed, false, false);
                        eprintln!("could not show the colors of the web: {}", e);
                    }
                }
            }
        }
        match self.sheet() {
            Some(sheet) => self.gpu.paint(output, canvas, sheet, clear),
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
            self.add_to_svg(canvas)?;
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
