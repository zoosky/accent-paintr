//! Canvas rendering.

use crate::{
    Options, Result, World,
    canvas::*,
    gpu::*,
    paint::*,
    preview::{self, Action, Keys},
    uniforms::*,
};
use glium::{
    Frame, GlObject, Program, Surface,
    glutin::event_loop::{ControlFlow, EventLoop},
    texture::{Dimensions, MipmapsOption, texture2d_multisample::Texture2dMultisample},
};
use glutin::platform::run_return::EventLoopExtRunReturn;
use palette::{
    encoding::{FromLinear, Srgb},
    stimulus::IntoStimulus,
};
use png::{BitDepth, ColorType, Encoder, PixelDimensions, SrgbRenderingIntent, Unit};
use rand_chacha::ChaCha20Rng;
use rayon::prelude::*;
use std::{
    path::PathBuf,
    rc::Rc,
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
    reason = "there is one per run, so its size on Linux does not matter"
)]
pub enum RenderStrategy<F1, F2> {
    Screen {
        get_frame: F1,
        events_loop: EventLoop<()>,
        keys: Keys,
        frame_time: Duration,
        texture_program: Rc<Program>,
        /// Has the size of the window, or of the output with `keep_paint`.
        buffer: Texture2dMultisample,
    },
    File {
        output_path: F2,
        buffer: Texture2dMultisample,
    },
}

/// Converts a painted pixel to sRGB, with the bits per channel of the type `T`.
///
/// Blending leaves colors multiplied by their opacity, while PNG stores them without it. Opacity is
/// not a color, so it stays linear. Shaders can produce NaN, which becomes 0.
fn encode_pixel<T>([red, green, blue, alpha]: [f32; 4]) -> [T; 4]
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

/// A render gate renders frames.
pub struct Renderer<'a, F1, F2> {
    pub strategy: &'a mut RenderStrategy<F1, F2>,
    pub gpu: &'a Gpu,
    pub options: Options,
    pub rng: &'a mut ChaCha20Rng,
    pub output_width: u32,
    pub output_height: u32,
}

impl<'a, F1: Fn() -> Frame + 'a, F2: Fn(usize, u64) -> PathBuf> Renderer<'a, F1, F2> {
    /// Render all of the frames for the composition. This will not return until until all frames of
    /// the composition have been rendered.
    pub fn render_frames(
        &mut self,
        mut f: impl FnMut(Context, &mut Canvas),
    ) -> Result<RenderReport> {
        let default_shader = self.gpu.default_shader();

        let mut next_frame = None;
        let mut shown: Option<(usize, Canvas)> = None;
        let end_frame = self.options.world.frames.map(|f| f + self.options.delay);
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
            let mut canvas = Canvas::new(default_shader.clone(), self.options.world.scale);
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
            // that one.
            if let Some((frame, canvas)) = &shown {
                let actions = self.read_actions();
                if let Some(report) = self.react(actions, *frame, canvas, &mut next_frame)? {
                    return Ok(report);
                }
            }

            self.render_frame(self.options.world.seed, frame, &canvas)?;

            // The first call also lets the system draw the window.
            let mut actions = self.read_actions();
            self.wait(&mut next_frame);
            actions.extend(self.read_actions());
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
                self.gpu.show_seed(self.options.world.seed, paused);
            }
            if !paused {
                return Ok(None);
            }

            self.wait(next_frame);
            if self.follow_window() {
                self.paint(canvas)?;
            }
            // Other windows may have covered this one.
            self.show()?;
            actions = self.read_actions();
        }
    }

    /// Waits until it is time for the next frame of the preview.
    fn wait(&self, next_frame: &mut Option<Instant>) {
        if let RenderStrategy::Screen { frame_time, .. } = &*self.strategy {
            let now = Instant::now();
            let next_frame = next_frame.get_or_insert(now + *frame_time);
            std::thread::sleep(wait_for_frame(next_frame, now, *frame_time));
        }
    }

    /// Shows the last painted frame in the window, if there is one.
    fn show(&self) -> Result<()> {
        let RenderStrategy::Screen {
            get_frame,
            buffer,
            texture_program,
            ..
        } = &*self.strategy
        else {
            return Ok(());
        };

        #[derive(UniformSet)]
        struct QuadUniforms {
            texture_in: Texture2dMultisample,
            samples: i32,
            left: i32,
            top: i32,
            width: i32,
            height: i32,
            window_height: i32,
        }

        let mut frame = get_frame();
        let window = frame.get_dimensions();
        let (width, height) = preview::fit((self.output_width, self.output_height), window);

        let shader = self.gpu.build_shader(
            texture_program.clone(),
            QuadUniforms {
                samples: buffer.samples() as i32,
                // The picture is in the middle of the window.
                left: (window.0.saturating_sub(width) / 2) as i32,
                top: (window.1.saturating_sub(height) / 2) as i32,
                width: width as i32,
                height: height as i32,
                window_height: window.1 as i32,
                texture_in: unsafe {
                    // Create a weak reference to the intermediate buffer, which we will draw
                    // to the frame buffer with a quad.
                    Texture2dMultisample::from_id(
                        self.gpu.ctx.get_context(),
                        TEXTURE_FORMAT,
                        buffer.get_id(),
                        /*owned=*/ false,
                        MipmapsOption::NoMipmap,
                        Dimensions::Texture2dMultisample {
                            width: buffer.dimensions().0,
                            height: buffer.dimensions().1,
                            samples: buffer.samples(),
                        },
                    )
                },
            },
        );
        let mut quad_canvas = Canvas::new(shader.clone(), self.options.world.scale);
        quad_canvas.paint(Filled(self.options.world));

        let rendered = self.gpu.render(
            self.output_width,
            self.output_height,
            quad_canvas.elements(),
            &mut frame,
        );
        // A frame has to be finished, even if painting it failed.
        frame.finish()?;
        rendered
    }

    /// Saves the frame in the window as it would be exported, and returns the file.
    fn save_preview(&self, frame: usize, canvas: &Canvas) -> Result<PathBuf> {
        let png = if self.options.keep_paint {
            // The canvas has only the paint of this frame, but the buffer has the size of the output.
            let buffer = self.buffer();
            if buffer.dimensions() != (self.output_width, self.output_height) {
                anyhow::bail!("the picture is too large for the graphics card");
            }
            self.encode(buffer)?
        } else {
            let buffer = self
                .gpu
                .build_texture(self.output_width, self.output_height)?;
            buffer.as_surface().clear_color(0., 0., 0., 0.);
            self.gpu.render(
                self.output_width,
                self.output_height,
                canvas.elements(),
                &mut buffer.as_surface(),
            )?;
            self.encode(&buffer)?
        };
        let folder = std::env::current_dir()?;
        let seed = self.options.world.seed;
        Ok(preview::write_new_file(&folder, seed, frame, &png)?)
    }

    /// Returns a painted buffer as a PNG file.
    fn encode(&self, buffer: &Texture2dMultisample) -> Result<Vec<u8>> {
        let raw = self.gpu.read_to_ram(buffer)?;
        let pixels = raw.data.par_chunks(4).map(|p| [p[0], p[1], p[2], p[3]]);
        let (depth, pixels): (_, Vec<u8>) = if self.options.bits == 16 {
            // PNG stores the high byte first.
            let bytes = |p| encode_pixel(p).into_iter().flat_map(u16::to_be_bytes);
            (BitDepth::Sixteen, pixels.flat_map_iter(bytes).collect())
        } else {
            (
                BitDepth::Eight,
                pixels.flat_map_iter(encode_pixel::<u8>).collect(),
            )
        };
        let mut png = vec![];
        let mut encoder = Encoder::new(&mut png, raw.width, raw.height);
        encoder.set_color(ColorType::Rgba);
        encoder.set_depth(depth);
        // Some programs take files with 16 bits as linear light if they do not say what they hold.
        encoder.set_source_srgb(SrgbRenderingIntent::Perceptual);
        encoder.set_pixel_dims(self.options.dpi.map(pixel_dimensions));
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&pixels)?;
        writer.finish()?;
        Ok(png)
    }

    /// Returns what the person asked for since the last call.
    fn read_actions(&mut self) -> Vec<Action> {
        let mut actions = vec![];
        if let RenderStrategy::Screen {
            events_loop, keys, ..
        } = self.strategy
        {
            events_loop.run_return(|event, _, control_flow| {
                // macOS sends keys only as window events, not as device events.
                if let glutin::event::Event::WindowEvent { event, .. } = event {
                    actions.extend(keys.read(&event));
                }

                *control_flow = ControlFlow::Exit;
            });
        }
        actions
    }

    /// The texture that is painted on.
    fn buffer(&self) -> &Texture2dMultisample {
        match &*self.strategy {
            RenderStrategy::Screen { buffer, .. } | RenderStrategy::File { buffer, .. } => buffer,
        }
    }

    /// Paints on top of what is there.
    fn paint(&self, canvas: &Canvas) -> Result<()> {
        self.gpu.render(
            self.output_width,
            self.output_height,
            canvas.elements(),
            &mut self.buffer().as_surface(),
        )
    }

    /// Gives the preview the size of the window. Returns whether a person has resized it, so that
    /// the frame has to be painted again.
    fn follow_window(&mut self) -> bool {
        // Older paint would be lost, so it is only scaled.
        if self.options.keep_paint {
            return false;
        }
        let output = (self.output_width, self.output_height);
        if let RenderStrategy::Screen { buffer, .. } = self.strategy {
            let (width, height) = preview::fit(output, self.gpu.window_size());
            // Without a new texture, the old one is scaled.
            if buffer.dimensions() != (width, height)
                && let Ok(texture) = self.gpu.build_preview_texture(width, height)
            {
                texture.as_surface().clear_color(0., 0., 0., 0.);
                *buffer = texture;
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
        if frame_number == 0 || !self.options.keep_paint {
            self.buffer().as_surface().clear_color(0., 0., 0., 0.);
        }
        self.paint(canvas)?;

        if let RenderStrategy::File { output_path, .. } = &*self.strategy
            && frame_number > self.options.delay
        {
            std::fs::write(
                output_path(frame_number, current_seed),
                self.encode(self.buffer())?,
            )?;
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
