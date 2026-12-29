#![cfg_attr(feature = "ci", deny(warnings))]

//! A brush for generative art.
//!
//! Implement [`Illustrator`], or pass a function to [`run_fn`], to paint. The [`prelude`] has
//! everything a painting needs. The guide is at <https://zoosky.github.io/accent-paintr/>.

// The derive macros name this crate.
extern crate self as accent_paintr;

mod glsl;
mod gpu;
mod noise_traits;
mod panel;
mod paper;
mod preview;
mod progress;
mod raster;
mod render;
mod settings;
mod svg;
mod video;
mod watch;
mod window;

pub mod attributes;
pub mod canvas;
pub mod forms;
pub mod gradient;
pub mod paint;
pub mod parameters;
pub mod path;
pub mod picture;
pub mod shaders;
pub mod text;
pub mod transforms;
pub mod uniforms;

/// Colors with hue, saturation and value, in linear light like everything that is painted.
///
/// The types of palette use sRGB if nothing else is given, and cannot be painted directly.
mod colors {
    use palette::encoding::{Linear, Srgb};

    pub type Hsv<S = Linear<Srgb>, T = f32> = palette::Hsv<S, T>;
    pub type Hsva<S = Linear<Srgb>, T = f32> = palette::Hsva<S, T>;
    pub type Hsl<S = Linear<Srgb>, T = f32> = palette::Hsl<S, T>;
    pub type Hsla<S = Linear<Srgb>, T = f32> = palette::Hsla<S, T>;
    pub type Hwb<S = Linear<Srgb>, T = f32> = palette::Hwb<S, T>;
    pub type Hwba<S = Linear<Srgb>, T = f32> = palette::Hwba<S, T>;
}

/// Everything needed for painting.
pub mod prelude {
    pub use self::{
        attributes::*,
        canvas::*,
        forms::*,
        gradient::*,
        paint::*,
        parameters::{Choice, Parameters},
        path::*,
        picture::*,
        text::*,
        transforms::*,
        uniforms::*,
    };
    pub use super::colors::{Hsl, Hsla, Hsv, Hsva, Hwb, Hwba};
    pub use super::*;
    pub use ::euclid;
    // palette has these two names as well.
    pub use noise::{self, Clamp, math, *};
    pub use noise_traits::*;
    pub use rand_chacha::ChaCha20Rng;
    pub use rayon::{self, prelude::*};

    pub use clap::Parser;
    pub use palette::{self, *};
    pub use rand::{self, Rng, RngExt, SeedableRng};

    pub use std::f32::consts::PI;
}

pub use self::{
    gpu::{Gpu, Shader},
    paper::PaperSize,
    render::Context,
    shaders::ShaderProgram,
};

use self::{
    gpu::*,
    prelude::*,
    preview::{Action, Seeds},
    raster::Method,
};
use anyhow::Error;
use clap::{Args, ValueEnum};
use euclid::{Point3D, Size2D, UnknownUnit, Vector2D, Vector3D};
use lyon_path::math::Point;
use parameters::{Controls, Value as ParameterValue};
use progress::Progress;
use render::*;
use settings::Commit;
use std::{
    cell::RefCell,
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
    rc::Rc,
    time::Duration,
};
use svg::Svg;
use video::Video;
use watch::{State, Watcher};

/// A two dimensional point.
pub type P2 = Point;

/// A three dimensional point.
pub type P3 = Point3D<f32, UnknownUnit>;

/// A two dimensional vector.
pub type V2 = Vector2D<f32, UnknownUnit>;

/// A three dimensional vector.
pub type V3 = Vector3D<f32, UnknownUnit>;

/// A two dimensional size.
pub type S2 = Size2D<f32, UnknownUnit>;

/// An angle.
pub type Angle = euclid::Angle<f32>;

/// A value or an error.
pub type Result<T> = std::result::Result<T, Error>;

/// Command line options for a painting run.
///
/// Construct with `Options::from_args()` to run the CLI.
#[derive(Parser, Debug, Clone)]
#[command(name = "accent-paintr", version, about, long_about = None)]
pub struct Options {
    #[command(flatten)]
    pub world: World,

    /// Compare seeds, or repeat the preview.
    ///
    ///   * When rendering a limited number of frames to screen, the preview will not close.
    ///
    ///   * When rendering to file, every frame will be rendered with a different seed.
    #[arg(short = 'b', long = "brainstorm")]
    pub brainstorm: bool,

    /// Build the painting again when you save its code, and go on with the same seed. This works for
    /// previews that are started with `cargo run`, on macOS and Linux.
    #[arg(long = "watch", conflicts_with = "output")]
    pub watch: bool,

    /// Keep the paint of the frame before, to build up a picture over many frames. Without this, each
    /// frame starts empty. A new seed always starts empty.
    #[arg(long = "keep-paint")]
    pub keep_paint: bool,

    /// The number of frames to delay saving to file. For example, if delay=100,
    /// 100 frames will be rendered silently and then the 101st and those after it
    /// will be saved to file.
    #[arg(short = 'd', long = "delay", default_value = "0")]
    pub delay: usize,

    /// Prefix of output path. Output is <prefix>/<seed>_<frame_number>.png, or .svg with --format svg.
    /// Videos are <prefix>/<seed>.mp4 or .gif, with all frames.
    #[arg(short = 'o', long = "output")]
    pub output: Option<PathBuf>,

    /// The kind of files to save. SVG files hold the paths, for plotters and for editing, but no
    /// custom shaders. Their width and height are those of the painting, or of the paper with --size.
    #[arg(long = "format", value_enum, default_value_t = FileFormat::Png)]
    pub format: FileFormat,

    /// The size for printing, instead of a scale: A0 to A6, letter, legal, tabloid, or a size such as
    /// 300x400mm, 30x40cm or 12x16in.
    ///
    /// The paper is turned to match the painting. If its proportions are different, there is an error.
    #[arg(long = "size", conflicts_with = "scale")]
    pub size: Option<PaperSize>,

    /// The dots per inch for printing. PNG files store it, so that other programs show the size on
    /// paper. With a paper size, it is 300 if it is not set, and also sets the number of pixels.
    #[arg(long = "dpi")]
    pub dpi: Option<f64>,

    /// The bits per color channel in PNG files, 8 or 16. With 16, gradients stay smooth when you edit
    /// the picture, but the files are larger.
    #[arg(long = "bits", default_value = "8")]
    pub bits: u8,
}

/// The kind of files that a painting is saved to.
#[derive(ValueEnum, Debug, Copy, Clone, PartialEq, Eq)]
pub enum FileFormat {
    /// Pixels
    Png,
    /// Paths
    Svg,
    /// A video of all frames. This needs the program ffmpeg
    Mp4,
    /// An animation of all frames, with at most 256 colors in each
    Gif,
}

impl FileFormat {
    pub(crate) fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Svg => "svg",
            Self::Mp4 => "mp4",
            Self::Gif => "gif",
        }
    }

    /// Whether all frames are in one file.
    pub(crate) fn is_video(self) -> bool {
        matches!(self, Self::Mp4 | Self::Gif)
    }
}

impl Options {
    /// Reads the options from the command line. Ends the program if they are wrong, or to show the
    /// help.
    pub fn from_args() -> Self {
        Self::parse()
    }
}

/// The world in which the painting takes place.
#[derive(Args, Debug, Copy, Clone)]
pub struct World {
    /// The RNG seed for this painting.
    #[arg(short = 'e', long = "seed", default_value = "0")]
    pub seed: u64,

    /// The width in coordinate space of the painting.
    ///
    /// Coordinate space may differ from output space. If width is 500 but scale is 10, the painting
    /// will have a coordinate space width of 500, but the final output will have a width of 5000 pixels.
    #[arg(short = 'w', long = "width", default_value = "512")]
    pub width: f32,
    /// The height in coordinate space of the painting.
    ///
    /// Coordinate space may differ from output space. If height is 500 but scale is 10, the painting
    /// will have a coordinate space height of 500, but the final output will have a height of 5000 pixels.
    #[arg(long = "height", default_value = "650")]
    pub height: f32,

    /// The scale of the output.
    ///
    /// The final output space is (width*scale)x(height*scale). This value is useful for painting
    /// and doing work at one quickly rendering resolution, and later exporting at a much higher
    /// resolution while preserving the composition exactly.
    ///
    /// This value may be needed when writing shaders or using other raster graphics, to adjust them
    /// for the real output size. Vector painting such as with paths should not need to consider this.
    #[arg(short = 's', long = "scale", default_value = "1.0")]
    pub scale: f32,

    /// The total number of frames in this painting. If it is not set, the preview runs until you
    /// close it, and one frame is saved to file.
    #[arg(short = 'f', long = "frames")]
    pub frames: Option<usize>,

    /// The number of frames (to try) to render per second.
    #[arg(short = 'r', long = "frames_per_second", default_value = "24")]
    pub framerate: usize,
}

impl World {
    /// Normalizes coordinates into the range [0, 1] by dividing them by the coordinate space dimensions.
    pub fn normalize(&self, p: P2) -> P2 {
        P2::new(p.x / self.width, p.y / self.height)
    }

    /// Returns the center of the coordinate space.
    pub fn center(&self) -> P2 {
        P2::new(self.width / 2.0, self.height / 2.0)
    }

    /// Returns a `Rect` representing the entire frame.
    pub fn rect(&self) -> Rect {
        Rect {
            bottom_left: P2::new(0., 0.),
            width: self.width,
            height: self.height,
        }
    }
}

/// Draws a rectangle path covering the entire canvas.
impl Paint for World {
    fn paint(&self, comp: &mut Canvas) {
        comp.line_to(P2::new(0.0, 0.0));
        comp.line_to(P2::new(self.width, 0.0));
        comp.line_to(P2::new(self.width, self.height));
        comp.line_to(P2::new(0.0, self.height));
        comp.line_to(P2::new(0.0, 0.0));
    }
}

/// A trait for types which paint canvases.
pub trait Illustrator: Sized {
    /// Constructs the illustrator.
    ///
    /// This would be a place to compile any GLSL or construct any expensive
    /// resources needed across the whole composition.
    fn setup(gpu: Gpu, world: World, rng: &mut ChaCha20Rng) -> Result<Self>;

    /// Paints a single frame.
    fn paint(&mut self, ctx: Context, canvas: &mut Canvas);
}

/// Run an illustrator defined by raw functions.
///
/// Takes a function that produces the function that should paint each frame.
pub fn run_fn<F>(
    options: Options,
    f: impl Fn(Gpu, World, &mut ChaCha20Rng) -> Result<F>,
) -> Result<()>
where
    F: FnMut(Context, &mut Canvas),
{
    run_loop(options, Controls::default(), |gpu, world, _, rng| {
        f(gpu, world, rng)
    })
}

/// Run an illustrator defined by raw functions, with parameters that a person can change with sliders
/// in the preview.
///
/// `Options::with_parameters` reads them from the command line. The function gets the current ones,
/// and runs again with the same seed after a change.
pub fn run_fn_with<P, F>(
    options: Options,
    parameters: P,
    f: impl Fn(Gpu, World, P, &mut ChaCha20Rng) -> Result<F>,
) -> Result<()>
where
    P: Parameters,
    F: FnMut(Context, &mut Canvas),
{
    let controls = Controls::new(&parameters);
    run_loop(options, controls, |gpu, world, values, rng| {
        f(gpu, world, P::from_values(values), rng)
    })
}

fn run_loop<F>(
    mut options: Options,
    mut controls: Controls,
    f: impl Fn(Gpu, World, &[ParameterValue], &mut ChaCha20Rng) -> Result<F>,
) -> Result<()>
where
    F: FnMut(Context, &mut Canvas),
{
    if ![8, 16].contains(&options.bits) {
        anyhow::bail!("--bits must be 8 or 16, but it is {}", options.bits);
    }
    if let Some(dpi) = options.dpi
        && !(dpi.is_finite() && dpi > 0.)
    {
        anyhow::bail!("--dpi must be above 0, but it is {}", dpi);
    }
    let world = &options.world;
    let numbers = [
        ("width", world.width),
        ("height", world.height),
        ("scale", world.scale),
        ("frames_per_second", world.framerate as f32),
    ];
    for (name, number) in numbers {
        if !(number.is_finite() && number > 0.) {
            anyhow::bail!("--{} must be above 0, but it is {}", name, number);
        }
    }
    let (output_width, output_height) = if let Some(size) = options.size {
        let dpi = *options.dpi.get_or_insert(paper::DEFAULT_DPI);
        let (output, scale) = size.output(&options.world, dpi)?;
        options.world.scale = scale;
        output
    } else {
        (
            (options.world.width * options.world.scale) as u32,
            (options.world.height * options.world.scale) as u32,
        )
    };
    if options.output.is_some()
        && options.format.is_video()
        && options.world.frames.unwrap_or(0) == 0
    {
        anyhow::bail!(
            "a video needs the number of frames, for example --frames {}",
            5 * options.world.framerate
        );
    }
    let options = options;

    // One frame is saved if there is no number. The painting still gets none, as in the preview.
    let frames = match options.output {
        Some(_) => options.world.frames.or(Some(1)),
        None => options.world.frames,
    };
    let is_watched = options.watch && options.output.is_none();
    let resumed = State::resume().filter(|_| is_watched);
    let watcher = is_watched
        .then(|| Watcher::start(resumed.is_some()))
        .transpose()?;
    if resumed.is_some() {
        controls.restore(&State::resume_parameters()[1]);
    }
    let controls = Rc::new(RefCell::new(controls));
    let commit = Commit::find();
    let number_width = frames.unwrap_or(0).to_string().chars().count();

    let (gpu, mut strategy) = if let Some(base_path) = options.output.clone() {
        let gpu = Gpu::new()?;
        let sheet = match options.format {
            FileFormat::Svg => None,
            FileFormat::Png | FileFormat::Mp4 | FileFormat::Gif => {
                let output = (output_width, output_height);
                check_size(&options, output, gpu.largest_side())?;
                Some(gpu.build_sheet(output.0, output.1, Passes::FILE, options.keep_paint)?)
            }
        };
        let extension = options.format.extension();

        std::fs::create_dir_all(&base_path)
            .map_err(|e| anyhow::anyhow!("could not create {}: {}", base_path.display(), e))?;

        (
            gpu,
            RenderStrategy::File {
                sheet,
                output_path: move |frame_number: usize, seed: u64| {
                    let mut base_path = base_path.clone();
                    base_path.push(format!(
                        "{}_{number:>0width$}.{extension}",
                        seed,
                        number = frame_number,
                        width = number_width
                    ));
                    base_path
                },
            },
        )
    } else {
        let (gpu, mut window) = Gpu::with_window(
            output_width,
            output_height,
            resumed.map(|state| state.window),
        )?;
        if !controls.borrow().parameters.is_empty() {
            window.add_panel(controls.clone())?;
        }
        let window_sheet = || {
            let (width, height) = preview::fit((output_width, output_height), window.size());
            gpu.build_sheet(width, height, Passes::PREVIEW, options.keep_paint)
        };
        let sheet = if options.keep_paint {
            // Paint from earlier frames cannot be painted again for saving, so it is kept in the
            // size of the output. If that is too large, only saving does not work.
            gpu.build_sheet(output_width, output_height, Passes::FILE, true)
                .or_else(|_| window_sheet())?
        } else {
            window_sheet()?
        };
        let frame_time = Duration::from_secs_f64(1. / options.world.framerate as f64);

        (
            gpu,
            RenderStrategy::Screen {
                window,
                frame_time,
                sheet,
            },
        )
    };

    let has_pixels = options.output.is_none() || options.format != FileFormat::Svg;
    if has_pixels && !gpu.is_precise() && (options.bits == 16 || options.keep_paint) {
        eprintln!(
            "This graphics card calculates colors with 11 bits. Fine gradients can have steps, and \
             very thin layers of paint can get lost."
        );
    }

    let mut seeds = Seeds::new(resumed.map_or(options.world.seed, |state| state.seed));
    let mut shown_seed = None;
    let mut was_shown = false;
    if resumed.is_some() {
        preview::tell("started again with the new code");
    } else if options.output.is_none() {
        preview::tell(preview::KEYS);
        if !controls.borrow().parameters.is_empty() {
            preview::tell("      P to show or hide the parameters");
        }
    }
    let mut render_count = 0;
    let total = match options.output {
        Some(_) => frames.unwrap_or(1),
        None => 0,
    };
    let mut progress = Progress::new(total, options.delay);
    let mut video = match &options.output {
        Some(folder) if options.format.is_video() => {
            let format = options.format;
            let file = folder.join(format!("{}.{}", options.world.seed, format.extension()));
            let texts =
                settings::describe_video(&options, commit.as_ref(), &controls.borrow().arguments());
            let size = (output_width, output_height);
            let framerate = options.world.framerate;
            Some(Video::new(format, file, size, framerate, &texts)?)
        }
        _ => None,
    };
    let mut svg = Svg::new(&options.world, options.size);
    loop {
        let current_seed = seeds.current();
        if let RenderStrategy::Screen { window, .. } = &strategy {
            window.show_seed(current_seed, false);
            if shown_seed.replace(current_seed) != Some(current_seed) {
                preview::tell(&format!("seed {}", current_seed));
            }
        }

        let mut rng = ChaCha20Rng::seed_from_u64(current_seed);
        let world = World {
            seed: current_seed,
            ..options.world
        };
        let now = controls.borrow().clone();
        let mut run = || -> Result<RenderReport> {
            let mut paint_fn = f(gpu.clone(), world, &now.values, &mut rng)?;

            let mut renderer = Renderer {
                strategy: &mut strategy,
                gpu: &gpu,
                options: Options {
                    world,
                    ..options.clone()
                },
                frames: match (options.brainstorm, options.output.as_ref()) {
                    (true, Some(_)) => Some(1),
                    _ => frames,
                },
                commit: commit.as_ref(),
                progress: &mut progress,
                svg: &mut svg,
                video: &mut video,
                watcher: watcher.as_ref(),
                parameters: now.arguments(),
                rng: &mut rng,
                output_width,
                output_height,
            };

            renderer.render_frames(|ctx, canvas| paint_fn(ctx, canvas))
        };
        // A mistake in the new code or a bad value must not end the preview.
        let can_go_on = watcher.is_some()
            || (was_shown && options.output.is_none() && !now.parameters.is_empty());
        let report = if !can_go_on {
            run()?
        } else {
            match catch_unwind(AssertUnwindSafe(run)) {
                Ok(Ok(report)) => report,
                failed => {
                    // Panics are printed already.
                    if let Ok(Err(e)) = failed {
                        eprintln!("Error: {:?}", e);
                    }
                    let what = match (&watcher, now.parameters.is_empty()) {
                        (Some(_), true) => "the code",
                        (Some(_), false) => "the code or a parameter",
                        (None, _) => "a parameter",
                    };
                    preview::tell(&format!(
                        "the painting has stopped, change {} to go on",
                        what
                    ));
                    let output = (output_width, output_height);
                    wait_for_change(&mut strategy, watcher.as_ref(), output)?
                }
            }
        };

        was_shown = true;
        if report.rebuild.contains(&Action::Replace)
            && let Some(watcher) = &watcher
            && let RenderStrategy::Screen { window, .. } = &strategy
        {
            // Keys may have been pressed at the same time.
            for action in report.rebuild {
                seeds.apply(action);
            }
            let state = State {
                seed: seeds.current(),
                window: window.state((output_width, output_height)),
            };
            return Err(watcher.replace(state, &controls.borrow()));
        }
        if !report.rebuild.is_empty() {
            if report.rebuild.contains(&Action::Restart) {
                // Many paintings look the same after a restart.
                preview::tell("started again");
            }
            for action in report.rebuild {
                seeds.apply(action);
            }
        } else if options.brainstorm
            && options.output.is_some()
            && render_count + 1 < frames.unwrap_or(usize::MAX)
        {
            if !seeds.next() {
                anyhow::bail!("there is no seed after {}", current_seed);
            }
        } else if report.explicit_quit || !options.brainstorm || options.output.is_some() {
            break;
        }

        render_count += 1;
    }
    if let Some(folder) = &options.output {
        match video {
            Some(video) => progress.end(&video.finish()?),
            None => progress.end(folder),
        }
    }

    Ok(())
}

/// Waits after an error until there is new code, or until the person asks for something.
fn wait_for_change<F>(
    strategy: &mut RenderStrategy<F>,
    watcher: Option<&Watcher>,
    output: (u32, u32),
) -> Result<RenderReport> {
    let mut report = RenderReport {
        explicit_quit: false,
        rebuild: vec![],
    };
    while let RenderStrategy::Screen { window, sheet, .. } = strategy
        && !report.explicit_quit
        && report.rebuild.is_empty()
    {
        // The sliders still work.
        if window.has_old_panel() {
            window.show(sheet, output)?;
        }
        report.rebuild = window.read_actions(Duration::from_millis(33));
        report.explicit_quit = report.rebuild.contains(&Action::Quit);
        report
            .rebuild
            .retain(|action| ![Action::Quit, Action::Save, Action::Pause].contains(action));
        if watcher.is_some_and(Watcher::is_ready) {
            report.rebuild.push(Action::Replace);
        }
    }
    if report.explicit_quit {
        report.rebuild.clear();
    }
    Ok(report)
}

/// Returns an error if the graphics card cannot paint a picture of this size, with an option that
/// makes it fit.
fn check_size(options: &Options, output: (u32, u32), limit: u32) -> Result<()> {
    let world = &options.world;
    if output.0 == 0 || output.1 == 0 {
        anyhow::bail!(
            "a painting of {} by {} with --scale {} has less than a pixel",
            world.width,
            world.height,
            world.scale
        );
    }
    let longest = output.0.max(output.1);
    if longest <= limit {
        return Ok(());
    }
    let fits = f64::from(limit) / f64::from(longest);
    if f64::from(output.0.min(output.1)) * fits < 1.01 {
        anyhow::bail!(
            "a picture of {} by {} pixels is too long and thin for this graphics card, which can \
             only paint {} by {}",
            output.0,
            output.1,
            limit,
            limit
        );
    }
    // Rounded down, with three digits.
    let round = |number: f64| {
        let digits = 10_f64.powf(2. - number.log10().floor());
        (number * digits).floor() / digits
    };
    let option = match options.size {
        Some(_) => {
            let dpi = options.dpi.unwrap_or(paper::DEFAULT_DPI);
            format!(
                "--dpi {}",
                round(dpi * f64::from(limit) / f64::from(longest))
            )
        }
        None => {
            let side = f64::from(world.width.max(world.height));
            format!("--scale {}", round(f64::from(limit) / side))
        }
    };
    anyhow::bail!(
        "the picture would have {} by {} pixels, but this graphics card can only paint {} by {}. \
         Use at most {}",
        output.0,
        output.1,
        limit,
        limit,
        option
    )
}

/// Run an illustrator.
pub fn run<I: Illustrator>(options: Options) -> Result<()> {
    run_fn(options, |gpu, world, rng| {
        let mut illustrator = I::setup(gpu, world, rng)?;
        Ok(move |ctx: Context, canvas: &mut Canvas| illustrator.paint(ctx, canvas))
    })
}

#[cfg(test)]
mod test {
    use super::{check_size, prelude::*};

    #[test]
    fn pictures_that_are_too_large_get_a_size_that_fits() {
        let limit = 16384;
        let suggestion = |args: &str| {
            let mut options = Options::parse_from(format!("test {}", args).split(' '));
            let world = &mut options.world;
            let output = match options.size {
                Some(size) => {
                    let (output, scale) = size.output(world, options.dpi.unwrap()).unwrap();
                    world.scale = scale;
                    output
                }
                None => (
                    (world.width * world.scale) as u32,
                    (world.height * world.scale) as u32,
                ),
            };
            check_size(&options, output, limit).map_err(|e| {
                let text = e.to_string();
                text.split("Use at most ")
                    .nth(1)
                    .unwrap_or(&text)
                    .to_string()
            })
        };
        assert_eq!(suggestion("--scale 400"), Err("--scale 25.2".to_string()));
        assert_eq!(suggestion("--scale 25.2"), Ok(()));
        assert_eq!(
            suggestion("--width 200000 --height 100"),
            Err("--scale 0.0819".to_string())
        );
        assert_eq!(
            suggestion("--width 200000 --height 100 --scale 0.0819"),
            Ok(())
        );
        let thin = suggestion("--width 200000 --height 10").unwrap_err();
        assert!(thin.contains("too long and thin"));
        let paper = "--width 841 --height 1189 --size A0 --dpi";
        let dpi = suggestion(&format!("{} 1200", paper)).unwrap_err();
        assert_eq!(dpi, "--dpi 350");
        assert_eq!(suggestion(&format!("{} 350", paper)), Ok(()));
    }

    /// If this fails after an update, seeds give other pictures than before.
    #[test]
    fn seeds_stay_valid() {
        let mut rng = ChaCha20Rng::seed_from_u64(7);
        assert_eq!(rng.random::<u32>(), 659178777);
        assert_eq!(rng.random_range(0.0..1_f32), 0.023335576);
        assert_eq!(rng.random_range(0..1000_usize), 836);
        assert_eq!(rng.random_range(0..1000_i32), 534);
        let coins: Vec<_> = (0..8).map(|_| rng.random_bool(0.5)).collect();
        assert_eq!(coins, [false, true, true, true, true, false, false, false]);
        let noise = Fbm::<Perlin>::new(7).noise(P2::new(0.31, 1.7));
        assert!((noise + 0.14372535).abs() < 1e-5, "{}", noise);
    }
}
