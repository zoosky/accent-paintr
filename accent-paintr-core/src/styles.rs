//! Finished designs for illustrations. Each one works with any title, and with or without a photo.
//!
//! ```no_run
//! # use accent_paintr_core::prelude::*;
//! # fn main() -> Result<()> {
//! let paintings = styles::all(&Font::load("InstrumentSans.ttf")?);
//! let picture = paintings.paint("style: rings\ntitle: Wind", &RecipeOptions::default())?;
//! # Ok(())
//! # }
//! ```

use crate::{
    Align, Canvas, Choice, Context, Font, Image, Joined, LineCorners, LineEnds, Look, Mark, P2,
    Paintings, Parameters, Photo, PlaceOptions, PlacedImage, Rect, Result, Shade, StrokeOptions,
    Title, TitleStyle, Translate, V2, VerticalAlign, World, contrast, hex, place::fit,
};
use lyon_path::{Path, PathEvent};
use noise::{Fbm, NoiseFn, Perlin};
use palette::{IntoColor, LinSrgb, Oklch, convert::FromColorUnclamped};
use rand::{RngExt, seq::SliceRandom};
use rand_chacha::ChaCha20Rng;
use std::f32::consts::{PI, TAU};

/// The contrast of a title on a plain color. It is a bit higher than the 4.5 of WCAG, because programs
/// round colors.
const CONTRAST: f32 = 5.;

/// The most parts of lines that show a photo in `field`.
const MOST_PARTS: usize = 40_000;

/// A set of colors. They come from the main color, apart from the ground of `Paper` and `Night`.
#[derive(Choice, Debug, Copy, Clone, PartialEq, Eq)]
pub enum Colors {
    /// The set that suits the style best, and the original colors of a photo.
    Auto,
    /// Warm white, like paper.
    Paper,
    /// Dark blue.
    Night,
    /// The main color itself.
    Color,
    /// A light tone of the main color.
    Soft,
}

/// How thick the letters of the title are.
#[derive(Choice, Debug, Copy, Clone, PartialEq, Eq)]
pub enum Weight {
    /// The font as it is.
    Auto,
    Normal,
    /// This and `Normal` need a font file that has all weights, see `Font::with_weight`.
    Bold,
}

/// Where the title is.
#[derive(Choice, Debug, Copy, Clone, PartialEq, Eq)]
pub enum Place {
    /// A calm part of the photo, or the lower left without one.
    Auto,
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}

impl Place {
    fn aligns(self) -> Option<(Align, VerticalAlign)> {
        Some(match self {
            Place::Auto => return None,
            Place::TopLeft => (Align::Left, VerticalAlign::Top),
            Place::Top => (Align::Center, VerticalAlign::Top),
            Place::TopRight => (Align::Right, VerticalAlign::Top),
            Place::Left => (Align::Left, VerticalAlign::Middle),
            Place::Center => (Align::Center, VerticalAlign::Middle),
            Place::Right => (Align::Right, VerticalAlign::Middle),
            Place::BottomLeft => (Align::Left, VerticalAlign::Bottom),
            Place::Bottom => (Align::Center, VerticalAlign::Bottom),
            Place::BottomRight => (Align::Right, VerticalAlign::Bottom),
        })
    }
}

/// The shapes of `blocks`.
#[derive(Choice, Debug, Copy, Clone, PartialEq, Eq)]
pub enum Shapes {
    Round,
    Angular,
    Mixed,
}

/// Defines the parameters of a style. The first seven are the same everywhere, so that a recipe still
/// works after a change of its style.
macro_rules! parameters {
    ($(#[$about:meta])* $name:ident { $($rest:tt)* }) => {
        $(#[$about])*
        #[derive(Parameters, Debug, Clone)]
        pub struct $name {
            #[parameter(default = "Untitled")]
            pub title: String,
            /// A second line, such as the name of the author
            #[parameter(default = "")]
            pub note: String,
            /// The weight of the title
            #[parameter(default = Weight::Auto)]
            pub weight: Weight,
            pub photo: Photo,
            /// What screen readers say instead of the title and the style
            #[parameter(default = "")]
            pub description: String,
            /// The main color
            #[parameter(default = hex(0xe4572e))]
            pub color: LinSrgb,
            /// The set of colors
            #[parameter(default = Colors::Auto)]
            pub colors: Colors,
            $($rest)*
        }

        impl $name {
            fn basics(&self) -> Basics<'_> {
                Basics {
                    title: &self.title,
                    note: &self.note,
                    weight: self.weight,
                    photo: self.photo.image(),
                    description: &self.description,
                    color: self.color,
                    colors: self.colors,
                    place: Place::Auto,
                }
            }
        }
    };
}

parameters! {
    /// The parameters of [`rings`].
    Rings {
        /// Where the title is
        #[parameter(default = Place::Auto)]
        pub place: Place,
        /// How many arcs there are from the center to the edge
        #[parameter(default = 60, min = 8, max = 160)]
        pub rings: u32,
        /// How much of the arcs is missing
        #[parameter(default = 0.5, min = 0., max = 1.)]
        pub gaps: f32,
        /// How thick the arcs are
        #[parameter(default = 1., min = 0.5, max = 3.)]
        pub thickness: f32,
    }
}

parameters! {
    /// The parameters of [`field`].
    Field {
        /// Where the title is
        #[parameter(default = Place::Auto)]
        pub place: Place,
        /// How many lines fit side by side
        #[parameter(default = 90, min = 20, max = 160)]
        pub lines: u32,
        /// How much the lines bend
        #[parameter(default = 0.5, min = 0., max = 1.)]
        pub bend: f32,
        /// How thick the lines are
        #[parameter(default = 1., min = 0.5, max = 3.)]
        pub thickness: f32,
    }
}

parameters! {
    /// The parameters of [`strokes`].
    Strokes {
        /// Where the title is
        #[parameter(default = Place::Auto)]
        pub place: Place,
        #[parameter(default = Mark::Strokes)]
        pub mark: Mark,
        /// How much of the photo is left
        #[parameter(default = 0.6, min = 0., max = 1.)]
        pub detail: f32,
        /// How thick the largest strokes are
        #[parameter(default = 1., min = 0.5, max = 3.)]
        pub thickness: f32,
    }
}

parameters! {
    /// The parameters of [`blocks`].
    Blocks {
        #[parameter(default = Shapes::Mixed)]
        pub shapes: Shapes,
        /// How many shapes fit side by side
        #[parameter(default = 3, min = 2, max = 8)]
        pub rows: u32,
    }
}

mod layers;
mod network;
mod print;
#[cfg(feature = "scripts")]
mod scripted;

pub use self::{
    layers::{Layers, layers},
    network::{Network, network},
    print::{Print, print},
};

#[cfg(feature = "scripts")]
pub(crate) use self::scripted::{Scripted, scripted};

/// The fonts of a picture, such as those of the website that shows it.
#[derive(Debug, Clone)]
pub struct Fonts {
    pub title: Font,
    /// The font of the second line.
    pub note: Font,
}

/// Uses the same font for all texts.
impl From<&Font> for Fonts {
    fn from(font: &Font) -> Self {
        Self {
            title: font.clone(),
            note: font.clone(),
        }
    }
}

/// Returns all styles for recipes, with their texts in these fonts. One [`Font`] is enough.
///
/// With the feature `scripts`, recipes can also have a script.
pub fn all(fonts: impl Into<Fonts>) -> Paintings {
    let fonts = fonts.into();
    let [for_rings, for_field, for_strokes, for_blocks] = [(); 4].map(|()| fonts.clone());
    let [for_layers, for_print, for_network] = [(); 3].map(|()| fonts.clone());
    let paintings = Paintings::new();
    #[cfg(feature = "scripts")]
    let paintings = paintings.with_scripts(fonts);
    paintings
        .add("rings", move |world, look, rng| {
            rings(&for_rings, world, look, rng)
        })
        .add("field", move |world, look, rng| {
            field(&for_field, world, look, rng)
        })
        .add("strokes", move |world, look, rng| {
            strokes(&for_strokes, world, look, rng)
        })
        .add("blocks", move |world, look, rng| {
            blocks(&for_blocks, world, look, rng)
        })
        .add("layers", move |world, look, rng| {
            layers(&for_layers, world, look, rng)
        })
        .add("print", move |world, look, rng| {
            print(&for_print, world, look, rng)
        })
        .add("network", move |world, look, rng| {
            network(&for_network, world, look, rng)
        })
        // All styles have the same presets, so that a series can change its style.
        .preset("rings", "calm", "colors: soft\nrings: 24\ngaps: 0.75")
        .preset(
            "rings",
            "bold",
            "colors: color\nrings: 20\ngaps: 0.4\nthickness: 3",
        )
        .preset("rings", "fine", "colors: paper\nrings: 130\nthickness: 0.6")
        .preset("field", "calm", "colors: soft\nlines: 60\nbend: 0.15")
        .preset(
            "field",
            "bold",
            "colors: color\nlines: 32\nbend: 0.6\nthickness: 1.3",
        )
        .preset("field", "fine", "colors: paper\nlines: 140\nthickness: 0.8")
        .preset(
            "strokes",
            "calm",
            "colors: soft\ndetail: 0.3\nthickness: 1.4",
        )
        .preset(
            "strokes",
            "bold",
            "colors: color\ndetail: 0.1\nthickness: 2.6",
        )
        .preset(
            "strokes",
            "fine",
            "colors: paper\ndetail: 0.85\nthickness: 0.6",
        )
        .preset("blocks", "calm", "colors: soft\nshapes: round\nrows: 3")
        .preset("blocks", "bold", "colors: color\nshapes: angular\nrows: 2")
        .preset("blocks", "fine", "colors: paper\nshapes: mixed\nrows: 6")
        .preset("layers", "calm", "colors: soft\nlayers: 3\nrough: 0")
        .preset("layers", "bold", "colors: color\nlayers: 4\nrough: 0.6")
        .preset("layers", "fine", "colors: paper\nlayers: 9\nrough: 0.8")
        .preset("print", "calm", "colors: soft\ndots: 60\nshift: 0.2")
        .preset("print", "bold", "colors: color\ndots: 26\nshift: 1")
        .preset("print", "fine", "colors: paper\ndots: 140\nshift: 0.2")
        .preset("network", "calm", "colors: soft\npoints: 200\nlinks: 2")
        .preset(
            "network",
            "bold",
            "colors: color\npoints: 160\nlinks: 4\nthickness: 3",
        )
        .preset(
            "network",
            "fine",
            "colors: paper\npoints: 1600\nthickness: 0.6",
        )
}

/// Fine arcs around a point next to the title. With a photo, they are on top of it.
pub fn rings(
    fonts: &Fonts,
    world: World,
    look: Rings,
    rng: &mut ChaCha20Rng,
) -> Result<impl FnMut(Context, &mut Canvas) + use<>> {
    check_proportions(&world)?;
    let basics = Basics {
        place: look.place,
        ..look.basics()
    };
    let palette = Palette::new(&basics, Colors::Night);
    let photo = basics.photo(&world, &palette);
    let layout = Layout::new(fonts, &world, &basics, photo.as_ref(), &palette)?;
    let art = match &photo {
        Some(photo) => on_photo(photo, layout.ink, &palette),
        None => palette.art,
    };
    let short = world.width.min(world.height);
    let quiet = Quiet::new(&layout.title);
    let center = beside(&world, &layout.title);
    let corners = world.rect().vertices();
    let farthest = corners.map(|corner| (corner - center).length());
    let step = farthest.fold(0., f32::max) / look.rings as f32;
    let pad = layout.title.size() * 0.3;

    let mut arcs = vec![];
    for ring in 1..=look.rings {
        // A photo has details of its own.
        let is_shown = photo.is_none() || rng.random_bool(0.55);
        let radius = step * (ring as f32 + rng.random_range(-0.25..0.25));
        let width = short * [0.0016, 0.0016, 0.003, 0.006][rng.random_range(0..4)] * look.thickness;
        let color = art[[0, 0, 0, 1, 2][rng.random_range(0..5)]];
        let start = rng.random_range(0.0..TAU);
        let sweep = TAU * (1. - look.gaps * rng.random_range(0.0..1_f32));
        // Different distances, so that the space of the title has no visible edge.
        let pad = pad * rng.random_range(1.0..2.) + width;
        let is_visible = |angle: f32| {
            let point = center + V2::new(angle.cos(), angle.sin()) * radius;
            quiet.distance(point) > pad && is_near(&world, point, width)
        };
        if !is_shown {
            continue;
        }
        for (from, to) in visible_parts(start, sweep, short * 0.004 / radius, is_visible) {
            arcs.push((arc(center, radius, from, to), width, color));
        }
    }
    let dot = step.clamp(short * 0.012, short * 0.04);
    let has_dot = quiet.distance(center) > dot + pad;

    let text = basics.describe("fine arcs around a point");
    let ground = palette.ground;
    Ok(move |_: Context, canvas: &mut Canvas| {
        canvas.set_description(&text);
        paint_ground(
            canvas,
            &world,
            photo.as_ref(),
            ground,
            layout.shade.as_ref(),
        );
        canvas.set_line_ends(LineEnds::Round);
        for (path, width, color) in &arcs {
            canvas.set_color(*color);
            canvas.paint(path.iter());
            canvas.set_stroke_width(*width);
            canvas.stroke();
        }
        if has_dot {
            canvas.set_color(art[0]);
            canvas.paint(crate::Ellipse::circle(center, dot));
            canvas.fill();
        }
        layout.paint(canvas);
    })
}

/// Lines that flow around the title. With a photo, they have its colors.
pub fn field(
    fonts: &Fonts,
    world: World,
    look: Field,
    rng: &mut ChaCha20Rng,
) -> Result<impl FnMut(Context, &mut Canvas) + use<>> {
    check_proportions(&world)?;
    let basics = Basics {
        place: look.place,
        ..look.basics()
    };
    let mut palette = Palette::new(&basics, Colors::Paper);
    let photo = basics.photo(&world, &palette);
    if let Some(photo) = &photo {
        photo.image.check_pixels()?;
        if look.colors == Colors::Auto {
            let main = photo.image.colors(1)?.first().copied();
            let main = main.unwrap_or(look.color);
            (palette.ground, palette.ink) = readable(tone(main, 0.17, 0.5, 0.));
        }
    }
    // The photo is only visible in the lines, so the title is on a plain color.
    let plain = Layout::new(fonts, &world, &basics, None, &palette)?;
    let layout = match &photo {
        Some(photo) => Layout {
            title: Layout::new(fonts, &world, &basics, Some(photo), &palette)?.title,
            ..plain
        },
        None => plain,
    };
    let short = world.width.min(world.height);
    // Thick lines need more space.
    let usual = short / look.lines as f32;
    let distance = usual * (0.72 * look.thickness).max(1.);
    let thickest = usual * 0.72 * look.thickness;
    let flow = Flow {
        quiet: Quiet::new(&layout.title),
        pad: (layout.title.size() * 0.3).max(thickest / 2. + layout.title.size() * 0.15),
        reach: short * 0.3,
        center: layout.title_center(),
        across: V2::from_angle_and_length(
            crate::Angle::radians(PI / 2. + rng.random_range(-0.35..0.35)),
            1.,
        ),
        bend: look.bend * short * 0.45,
        size: short * 0.6,
        step: distance * 0.07,
        noise: Perlin::new(rng.random()),
    };
    let lines = flow.lines(&world, distance, rng);
    let colors = Fbm::<Perlin>::new(rng.random());
    let widths = Fbm::<Perlin>::new(rng.random());
    let noise = |noise: &Fbm<Perlin>, point: P2, size: f32| {
        let place = [point.x / (short * size), point.y / (short * size)].map(f64::from);
        noise.get(place) as f32
    };

    let mut paths: Vec<(Vec<P2>, f32, LinSrgb)> = vec![];
    match &photo {
        Some(photo) => {
            let photo = photo.shrunken(1. / distance);
            // Short parts, each with the color of the photo at its place. They are longer if there would
            // be too many for a web page.
            let steps: usize = lines.iter().map(Vec::len).sum();
            let length = steps.div_ceil(MOST_PARTS).max(4);
            for line in &lines {
                for part in part_of_lines(line, length) {
                    let Some(color) = photo.color_at(part[part.len() / 2]) else {
                        continue;
                    };
                    if color.alpha < 0.5 {
                        continue;
                    }
                    let color = LinSrgb::new(color.red, color.green, color.blue);
                    paths.push((part.to_vec(), thickest, color));
                }
            }
        }
        None => {
            for line in lines {
                let middle = line[line.len() / 2];
                let value = noise(&colors, middle, 0.7) + rng.random_range(-0.12..0.12);
                let color = match value {
                    v if v < -0.12 => palette.art[2],
                    v if v < 0.16 => palette.art[0],
                    _ => palette.art[1],
                };
                let width = 0.38 + 0.5 * noise(&widths, middle, 0.4);
                paths.push((line, usual * width.clamp(0.16, 0.7) * look.thickness, color));
            }
        }
    }

    let text = basics.describe("lines that flow around it");
    let ground = palette.ground;
    let ends = match photo {
        Some(_) => LineEnds::Flat,
        None => LineEnds::Round,
    };
    Ok(move |_: Context, canvas: &mut Canvas| {
        canvas.set_description(&text);
        paint_ground(canvas, &world, None, ground, None);
        canvas.set_line_ends(ends);
        canvas.set_line_corners(LineCorners::Round);
        for (points, width, color) in &paths {
            canvas.set_color(*color);
            canvas.set_stroke_width(*width);
            canvas.move_to(points[0]);
            points[1..].iter().for_each(|point| canvas.line_to(*point));
            canvas.stroke();
        }
        layout.paint(canvas);
    })
}

/// Brush strokes. With a photo, they paint it again, and without one, they have the colors of the set.
pub fn strokes(
    fonts: &Fonts,
    world: World,
    look: Strokes,
    rng: &mut ChaCha20Rng,
) -> Result<impl FnMut(Context, &mut Canvas) + use<>> {
    check_proportions(&world)?;
    let basics = Basics {
        place: look.place,
        ..look.basics()
    };
    let palette = Palette::new(&basics, Colors::Color);
    let (photo, size, layout, air) = match basics.photo(&world, &palette) {
        Some(photo) => {
            let layout = Layout::new(fonts, &world, &basics, Some(&photo), &palette)?;
            (photo, 0.025, layout, 0.)
        }
        None => {
            let layout = Layout::new(fonts, &world, &basics, None, &palette)?;
            let waves = waves(&world, &palette, layout.title.bounds(), rng);
            (waves, 0.05, layout, world.width.min(world.height) * 0.02)
        }
    };
    let title = layout.title.bounds();
    let calm = Rect {
        bottom_left: title.bottom_left - V2::new(air, air),
        width: title.width + 2. * air,
        height: title.height + 2. * air,
    };
    let options = StrokeOptions {
        mark: look.mark,
        size: world.width.max(world.height) * size * look.thickness,
        detail: look.detail,
        calm: Some(calm),
        ..StrokeOptions::new(&world)
    };
    let strokes = photo.strokes(&world, &options, rng)?;

    let text = basics.describe(match look.mark {
        Mark::Strokes => "wide brush strokes",
        Mark::Dots => "many dots of paint",
        Mark::Lines => "many thin lines of paint",
    });
    let ground = palette.ground;
    Ok(move |_: Context, canvas: &mut Canvas| {
        canvas.set_description(&text);
        paint_ground(canvas, &world, None, ground, None);
        canvas.paint(strokes.clone());
        if let Some(shade) = &layout.shade {
            canvas.paint(shade.clone());
        }
        layout.paint(canvas);
    })
}

/// Simple shapes beside the title, like a printed poster. With a photo, they show it in two colors.
pub fn blocks(
    fonts: &Fonts,
    world: World,
    look: Blocks,
    rng: &mut ChaCha20Rng,
) -> Result<impl FnMut(Context, &mut Canvas) + use<>> {
    check_proportions(&world)?;
    let basics = Basics {
        // The photo has two colors here, whichever set it is.
        colors: match look.colors {
            Colors::Auto => Colors::Paper,
            colors => colors,
        },
        ..look.basics()
    };
    let palette = Palette::new(&basics, Colors::Paper);
    let (cell, columns, rows, title) = with_space(&world, |is_tall| {
        grid(fonts, &world, &basics, look.rows as usize, is_tall)
    })?;
    let is_wide = is_wide(&world);
    let area = Rect {
        bottom_left: match is_wide {
            true => P2::new(world.width - cell * columns as f32, 0.),
            false => P2::new(0., world.height - cell * rows as f32),
        },
        width: cell * columns as f32,
        height: cell * rows as f32,
    };
    // The title of a tall picture is so high that there is space for shapes below it.
    let has_foot = is_tall(&world) && rows > 0 && cell < title.bounds().bottom_left.y * 0.9;
    let shown = if has_foot { world.rect() } else { area };
    let photo = basics
        .photo
        .map(|image| palette.duotone(image).covering(shown));
    let foot = (0..columns).filter(|_| has_foot);
    let foot = foot.map(|column| P2::new(column as f32 * cell, 0.));
    let corners = (0..rows).flat_map(|row| (0..columns).map(move |column| (column, row)));
    let corners =
        corners.map(|(column, row)| area.bottom_left + V2::new(column as f32, row as f32) * cell);

    let mut squares = vec![];
    let mut paths: Vec<(Vec<PathEvent>, LinSrgb)> = vec![];
    let mut photo_shapes: Vec<PathEvent> = vec![];
    for corner in corners.chain(foot) {
        let square = Rect {
            bottom_left: corner,
            width: cell,
            height: cell,
        };
        // Two different colors for the square and the shape. The ground is one of them more often.
        let mut colors = [
            palette.ground,
            palette.art[0],
            palette.art[1],
            palette.art[2],
        ];
        colors[1..].shuffle(rng);
        let first = rng.random_range(0..2_usize);
        let (behind, front) = (colors[first], colors[2]);
        let shape = shape(look.shapes, square, rng);
        let shows_photo = rng.random_bool(0.8);
        squares.push((square, behind));
        match photo {
            Some(_) if shows_photo => photo_shapes.extend(shape),
            _ => paths.push((shape, front)),
        }
    }

    // At least one shape shows the photo.
    if photo.is_some() && photo_shapes.is_empty() && !paths.is_empty() {
        photo_shapes = paths.swap_remove(rng.random_range(0..paths.len())).0;
    }
    // A long title can need the whole picture.
    let basics = Basics {
        photo: basics.photo.filter(|_| !photo_shapes.is_empty()),
        ..basics
    };

    let layout = Layout {
        title,
        ink: palette.ink,
        shade: None,
    };
    let text = basics.describe("simple shapes, like on a poster");
    let ground = palette.ground;
    Ok(move |_: Context, canvas: &mut Canvas| {
        canvas.set_description(&text);
        paint_ground(canvas, &world, None, ground, None);
        for (square, color) in &squares {
            canvas.set_color(*color);
            canvas.paint(*square);
            canvas.fill();
        }
        for (path, color) in &paths {
            canvas.set_color(*color);
            canvas.paint(path.iter().copied());
            canvas.fill();
        }
        if let Some(photo) = &photo
            && !photo_shapes.is_empty()
        {
            canvas.set_image(photo);
            canvas.paint(crate::Filled(Joined(photo_shapes.iter().copied())));
        }
        layout.paint(canvas);
    })
}

/// Returns an error for pictures that are extremely long. They have no space for a design, and art as
/// fine as their short side would never end.
fn check_proportions(world: &World) -> Result<()> {
    const MOST: f32 = 10.;
    let (short, long) = (world.width.min(world.height), world.width.max(world.height));
    if long > short * MOST {
        anyhow::bail!(
            "a style needs a picture whose longer side is at most {} times the shorter one, but this is \
             {} by {}",
            MOST,
            world.width,
            world.height
        );
    }
    Ok(())
}

/// The parameters that all styles have.
#[derive(Copy, Clone)]
struct Basics<'a> {
    title: &'a str,
    note: &'a str,
    weight: Weight,
    photo: Option<&'a Image>,
    description: &'a str,
    color: LinSrgb,
    colors: Colors,
    place: Place,
}

impl Basics<'_> {
    /// Returns the photo behind the whole picture, in the colors of the set.
    fn photo(&self, world: &World, palette: &Palette) -> Option<PlacedImage> {
        let photo = self.photo?;
        let photo = match self.colors {
            Colors::Auto => photo.clone(),
            _ => palette.duotone(photo),
        };
        Some(photo.covering(world.rect()))
    }

    fn title_font(&self, fonts: &Fonts) -> Result<Font> {
        let (name, weight) = match self.weight {
            Weight::Auto => return Ok(fonts.title.clone()),
            Weight::Normal => ("normal", 400.),
            Weight::Bold => ("bold", 700.),
        };
        let font = fonts.title.with_weight(weight);
        font.map_err(|error| anyhow::anyhow!("weight cannot be {:?}: {}", name, error))
    }

    fn style(&self, fonts: &Fonts, world: &World, is_tall: bool) -> TitleStyle {
        let style = TitleStyle::new(world);
        // A tall picture is for the full screen of a phone, where small letters are hard to read.
        let (smallest, note_size) = match is_tall {
            true => (world.width * 0.06, world.width * 0.05),
            false => (style.smallest, style.note_size),
        };
        TitleStyle {
            note: Some(self.note.trim())
                .filter(|note| !note.is_empty())
                .map(str::to_string),
            smallest,
            note_font: Some(fonts.note.clone()),
            note_size,
            ..style
        }
    }

    /// Returns a text for people who cannot see the picture. Nobody knows what the photo shows, so the
    /// author can write a better one.
    fn describe(&self, art: &str) -> String {
        if !self.description.trim().is_empty() {
            return self.description.trim().to_string();
        }
        let photo = if self.photo.is_some() {
            "a photo and "
        } else {
            ""
        };
        let names = [self.title, self.note].map(str::trim);
        let names: Vec<_> = names.into_iter().filter(|name| !name.is_empty()).collect();
        match names[..] {
            [] => format!("A picture with {}{}", photo, art),
            _ => format!("“{}”, with {}{}", names.join(" – "), photo, art),
        }
    }
}

/// The colors of a picture.
struct Palette {
    ground: LinSrgb,
    /// For letters on the ground.
    ink: LinSrgb,
    /// Colors that are visible on the ground.
    art: [LinSrgb; 3],
    /// For the dark and the bright parts of a photo.
    photo: [LinSrgb; 2],
}

impl Palette {
    fn new(basics: &Basics, auto: Colors) -> Self {
        let color = basics.color;
        let colors = match basics.colors {
            Colors::Auto => auto,
            colors => colors,
        };
        let deep = tone(color, 0.27, 0.6, 0.);
        let pale = tone(color, 0.94, 0.3, 0.);
        let (ground, art, photo) = match colors {
            Colors::Auto | Colors::Paper => {
                let ground = hex(0xf4efe6);
                let art = [within(color, 0.45, 0.68), tone(color, 0.5, 0.6, 175.), deep];
                (ground, art, [deep, ground])
            }
            Colors::Night => {
                let ground = hex(0x111827);
                let art = [
                    within(color, 0.62, 0.82),
                    tone(color, 0.7, 0.55, 175.),
                    tone(color, 0.92, 0.25, 0.),
                ];
                (ground, art, [ground, tone(color, 0.92, 0.45, 0.)])
            }
            Colors::Color => {
                let is_bright = Oklch::from_color_unclamped(color).l > 0.6;
                let second = if is_bright { 0.42 } else { 0.78 };
                let art = [pale, tone(color, second, 0.9, 25.), deep];
                (color, art, [deep, pale])
            }
            Colors::Soft => {
                let art = [
                    within(color, 0.5, 0.7),
                    tone(color, 0.78, 0.6, 30.),
                    tone(color, 0.38, 0.7, 0.),
                ];
                (tone(color, 0.93, 0.3, 0.), art, [deep, pale])
            }
        };
        let (ground, ink) = readable(ground);
        Self {
            ground,
            ink,
            art,
            photo,
        }
    }

    fn duotone(&self, photo: &Image) -> Image {
        photo.with_look(Look::duotone(self.photo[0], self.photo[1], 1.))
    }
}

/// Returns the color with another lightness from 0 to 1, with a part of its strength, and with its hue
/// moved by some degrees.
fn tone(color: LinSrgb, lightness: f32, strength: f32, hue: f32) -> LinSrgb {
    let mut tone = Oklch::from_color_unclamped(color);
    tone.l = lightness;
    tone.chroma *= strength;
    tone.hue += hue;
    tone.into_color()
}

/// Returns the color, but not darker or brighter than these.
fn within(color: LinSrgb, darkest: f32, brightest: f32) -> LinSrgb {
    let lightness = Oklch::from_color_unclamped(color).l;
    tone(color, lightness.clamp(darkest, brightest), 1., 0.)
}

/// Returns the ground and a color for letters on it. A ground of medium brightness is changed until
/// people can read them.
fn readable(ground: LinSrgb) -> (LinSrgb, LinSrgb) {
    let (light, dark) = (hex(0xfffdf8), hex(0x14151a));
    let is_dark = contrast(ground, light) >= contrast(ground, dark) * 0.7;
    let (ink, step) = if is_dark {
        (light, -0.01)
    } else {
        (dark, 0.01)
    };
    let first = Oklch::from_color_unclamped(ground).l;
    let tones = (1..100).map(|i| tone(ground, (first + step * i as f32).clamp(0., 1.), 1., 0.));
    let ground = std::iter::once(ground)
        .chain(tones)
        .find(|ground| contrast(*ground, ink) >= CONTRAST);
    (ground.unwrap_or(if is_dark { dark } else { light }), ink)
}

/// Returns colors for art on a photo: the strongest one of the photo, but bright or dark like the
/// letters.
fn on_photo(photo: &PlacedImage, ink: LinSrgb, palette: &Palette) -> [LinSrgb; 3] {
    let lightness = match contrast(ink, hex(0x000000)) > 4.5 {
        true => 0.86,
        false => 0.3,
    };
    // An image that is only a link has no colors.
    let colors = photo.image.colors(6).unwrap_or_default();
    let strongest = strongest(colors).unwrap_or(palette.art[0]);
    [tone(strongest, lightness, 1., 0.), ink, ink]
}

fn strongest(colors: Vec<LinSrgb>) -> Option<LinSrgb> {
    let strength = |color: &LinSrgb| Oklch::from_color_unclamped(*color).chroma;
    let colors = colors.into_iter();
    colors.max_by(|a, b| strength(a).total_cmp(&strength(b)))
}

/// A title at its place.
struct Layout {
    title: Title,
    ink: LinSrgb,
    shade: Option<Shade>,
}

impl Layout {
    fn new(
        fonts: &Fonts,
        world: &World,
        basics: &Basics,
        photo: Option<&PlacedImage>,
        palette: &Palette,
    ) -> Result<Self> {
        with_space(world, |is_tall| {
            Self::with_shape(fonts, world, basics, photo, palette, is_tall)
        })
    }

    fn with_shape(
        fonts: &Fonts,
        world: &World,
        basics: &Basics,
        photo: Option<&PlacedImage>,
        palette: &Palette,
        is_tall: bool,
    ) -> Result<Self> {
        let font = basics.title_font(fonts)?;
        let options = PlaceOptions {
            style: basics.style(fonts, world, is_tall),
            space: is_tall.then(|| safe_space(world)),
            place: basics.place.aligns(),
            ..PlaceOptions::new(world)
        };
        Ok(match photo {
            Some(photo) => {
                let placed = photo.title(world, &font, basics.title, &options)?;
                Self {
                    title: placed.title,
                    ink: placed.color,
                    shade: Some(placed.shade),
                }
            }
            None => {
                let (align, vertical) = basics
                    .place
                    .aligns()
                    .unwrap_or((Align::Left, VerticalAlign::Bottom));
                let (title, inner) = fit(world, &font, basics.title, &options, align)?;
                let free = inner.height - title.bounds().height;
                let up = match vertical {
                    VerticalAlign::Bottom => 0.,
                    VerticalAlign::Middle => free / 2.,
                    VerticalAlign::Top => free,
                };
                Self {
                    title: title.translate(V2::new(0., up)),
                    ink: palette.ink,
                    shade: None,
                }
            }
        })
    }

    fn title_center(&self) -> P2 {
        let bounds = self.title.bounds();
        bounds.bottom_left + V2::new(bounds.width, bounds.height) / 2.
    }

    /// Paints the letters. They are always the last path.
    fn paint(&self, canvas: &mut Canvas) {
        canvas.set_color(self.ink);
        canvas.paint(crate::Filled(self.title.clone()));
    }
}

fn paint_ground(
    canvas: &mut Canvas,
    world: &World,
    photo: Option<&PlacedImage>,
    color: LinSrgb,
    shade: Option<&Shade>,
) {
    canvas.set_color(color);
    canvas.paint(crate::Filled(*world));
    if let Some(photo) = photo {
        canvas.set_image(photo);
        canvas.paint(crate::Filled(*world));
    }
    if let Some(shade) = shade {
        canvas.paint(shade.clone());
    }
}

/// The places of the lines of a title, which art stays away from.
struct Quiet {
    lines: Vec<Rect>,
}

impl Quiet {
    fn new(title: &Title) -> Self {
        let lines = title.lines().iter().chain(title.note());
        let lines = lines.filter(|line| !line.letters().is_empty()).map(|line| {
            let events = line.letters().iter().flat_map(|letter| letter.outline());
            Rect::extent(events.flat_map(|event| match event {
                PathEvent::Begin { at } => [at; 3],
                PathEvent::Line { from, to } => [from, to, to],
                PathEvent::Quadratic { from, ctrl, to } => [from, ctrl, to],
                PathEvent::Cubic {
                    ctrl1, ctrl2, to, ..
                } => [ctrl1, ctrl2, to],
                PathEvent::End { last, .. } => [last; 3],
            }))
        });
        Self {
            lines: lines.collect(),
        }
    }

    /// Returns the distance to the nearest line of the title, or 0 in it.
    fn distance(&self, point: P2) -> f32 {
        let distances = self.lines.iter().map(|line| distance_to(*line, point));
        distances.fold(f32::MAX, f32::min)
    }

    /// Returns about the same distance, but less in the corners between long and short lines, so that
    /// lines go around them in a curve.
    fn soft_distance(&self, point: P2, softness: f32) -> f32 {
        let nearest = self.distance(point);
        let parts = self.lines.iter().map(|line| {
            let further = distance_to(*line, point) - nearest;
            (-further / softness).exp()
        });
        nearest - softness * parts.sum::<f32>().max(1.).ln()
    }
}

/// Returns the distance to a rectangle, or 0 in it.
fn distance_to(rect: Rect, point: P2) -> f32 {
    let from = point - rect.bottom_left;
    let outside = |place: f32, length: f32| (-place).max(place - length).max(0.);
    V2::new(outside(from.x, rect.width), outside(from.y, rect.height)).length()
}

/// Returns a point next to the title, on the side with more space.
fn beside(world: &World, title: &Title) -> P2 {
    let bounds = title.bounds();
    let gap = title.size() * 0.8;
    let place = |start: f32, length: f32, side: f32| {
        let end = start + length;
        let place = if side - end >= start {
            end + gap
        } else {
            start - gap
        };
        place.clamp(side * 0.08, side * 0.92)
    };
    P2::new(
        place(bounds.bottom_left.x, bounds.width, world.width),
        place(bounds.bottom_left.y, bounds.height, world.height),
    )
}

/// Whether a point is in the picture, or outside by less than the distance.
fn is_near(world: &World, point: P2, distance: f32) -> bool {
    (-distance..=world.width + distance).contains(&point.x)
        && (-distance..=world.height + distance).contains(&point.y)
}

/// Returns the parts of an arc that are visible, as angles.
fn visible_parts(
    start: f32,
    sweep: f32,
    step: f32,
    is_visible: impl Fn(f32) -> bool,
) -> Vec<(f32, f32)> {
    let count = (sweep / step.min(0.1)).ceil() as usize;
    let mut parts = vec![];
    let mut first = None;
    for i in 0..=count {
        let angle = start + sweep * i as f32 / count as f32;
        match (first, is_visible(angle)) {
            (None, true) => first = Some((angle, angle)),
            (Some((from, _)), true) => first = Some((from, angle)),
            (Some(part), false) => {
                parts.push(part);
                first = None;
            }
            (None, false) => {}
        }
    }
    parts.extend(first);
    // Very short ones look like dirt.
    parts.retain(|(from, to)| to - from > step * 6.);
    parts
}

/// Returns a part of a circle, as curves.
fn arc(center: P2, radius: f32, from: f32, to: f32) -> Path {
    let point = |angle: f32| center + V2::new(angle.cos(), angle.sin()) * radius;
    let count = ((to - from) / (PI / 4.)).ceil().max(1.);
    let step = (to - from) / count;
    let length = radius * 4. / 3. * (step / 4.).tan();
    let along = |angle: f32| V2::new(-angle.sin(), angle.cos()) * length;
    let mut path = Path::builder();
    path.begin(point(from));
    for i in 0..count as usize {
        let (a, b) = (from + step * i as f32, from + step * (i + 1) as f32);
        path.cubic_bezier_to(point(a) + along(a), point(b) - along(b), point(b));
    }
    path.end(false);
    path.build()
}

/// A direction for each point, which leads around the title.
struct Flow {
    quiet: Quiet,
    /// The distance to the title that stays free, and that in which the lines bend around it.
    pad: f32,
    reach: f32,
    center: P2,
    across: V2,
    bend: f32,
    size: f32,
    /// The distance between the points whose heights are compared.
    step: f32,
    noise: Perlin,
}

impl Flow {
    fn distance(&self, point: P2) -> f32 {
        self.quiet.soft_distance(point, self.pad * 2.)
    }

    /// Returns a height for each point. Lines at the same height never cross. It is 0 around the title,
    /// so they go around it.
    fn height(&self, point: P2) -> f32 {
        let place = [point.x / self.size, point.y / self.size].map(f64::from);
        let height = (point - self.center).dot(self.across);
        let part = ((self.distance(point) - self.pad) / self.reach).clamp(0., 1.);
        let around = part * (2. - part);
        (height + self.noise.get(place) as f32 * self.bend) * around
    }

    fn direction(&self, point: P2) -> Option<V2> {
        let step = self.step;
        let height = |x: f32, y: f32| self.height(point + V2::new(x, y));
        let along = V2::new(
            height(0., step) - height(0., -step),
            height(-step, 0.) - height(step, 0.),
        );
        let length = along.length();
        (length > 1e-4 * step).then(|| along / length)
    }

    /// Returns lines with about the same distance everywhere.
    fn lines(&self, world: &World, distance: f32, rng: &mut ChaCha20Rng) -> Vec<Vec<P2>> {
        let step = distance * 0.5;
        let mut taken = Taken::new(world, distance);
        // Another line from there would be a small loop too, and each takes long to follow.
        let mut loops = Taken::new(world, distance);
        let count = |side: f32| (side / distance).ceil() as usize;
        let mut starts: Vec<P2> = (0..count(world.width) * count(world.height))
            .map(|i| {
                let columns = count(world.width);
                let (x, y) = ((i % columns) as f32, (i / columns) as f32);
                let (x, y) = (x + rng.random::<f32>(), y + rng.random::<f32>());
                P2::new(x, y) * distance
            })
            .collect();
        starts.shuffle(rng);
        let mut lines = vec![];
        for start in starts {
            if self.distance(start) <= self.pad
                || taken.is_near(start, distance)
                || loops.is_near(start, distance * 0.5)
            {
                continue;
            }
            let [forward, back] = [1., -1.].map(|side| {
                let mut points = vec![];
                let mut point = start;
                let mut last = V2::zero();
                while points.len() < 1000 {
                    let Some(direction) = self.direction(point).map(|along| along * side) else {
                        break;
                    };
                    // A sharp turn is a place where the lines have no direction.
                    if last.dot(direction) < 0. {
                        break;
                    }
                    let middle = point + direction * step / 2.;
                    let direction = self
                        .direction(middle)
                        .map_or(direction, |along| along * side);
                    last = direction;
                    point += direction * step;
                    if !is_near(world, point, distance)
                        || self.distance(point) <= self.pad
                        || taken.is_near(point, distance * 0.8)
                    {
                        break;
                    }
                    points.push(point);
                }
                points
            });
            let line: Vec<P2> = back
                .into_iter()
                .rev()
                .chain([start])
                .chain(forward)
                .collect();
            // Short lines and small loops look like dirt.
            let extent = Rect::extent(line.iter().copied());
            let is_loop = step * line.len() as f32 > 2.2 * extent.width.max(extent.height);
            if is_loop && extent.width < self.reach {
                line.iter().for_each(|point| loops.add(*point));
                continue;
            }
            if line.len() < 12 {
                continue;
            }
            line.iter().for_each(|point| taken.add(*point));
            lines.push(rounded(line));
        }
        lines
    }
}

/// Returns a line without sharp corners, which thick lines would show.
fn rounded(mut line: Vec<P2>) -> Vec<P2> {
    const ROUNDS: usize = 6;
    for _ in 0..ROUNDS {
        let middles = line.windows(3).map(|p| {
            let [before, here, after] = [p[0], p[1], p[2]];
            here.lerp(before.lerp(after, 0.5), 0.5)
        });
        let middles: Vec<_> = middles.collect();
        let end = line.len() - 1;
        line[1..end].copy_from_slice(&middles);
    }
    line
}

/// Finds points that are near to others.
struct Taken {
    side: f32,
    columns: usize,
    cells: Vec<Vec<P2>>,
}

impl Taken {
    fn new(world: &World, side: f32) -> Self {
        // One more at each side, for points outside of the picture.
        let count = |length: f32| (length / side).ceil() as usize + 4;
        Self {
            side,
            columns: count(world.width),
            cells: vec![vec![]; count(world.width) * count(world.height)],
        }
    }

    fn cell(&self, point: P2) -> (usize, usize) {
        let index = |place: f32| ((place / self.side).floor() + 2.).max(1.) as usize;
        (index(point.x).min(self.columns - 2), index(point.y))
    }

    fn add(&mut self, point: P2) {
        let (column, row) = self.cell(point);
        if let Some(cell) = self.cells.get_mut(row * self.columns + column) {
            cell.push(point);
        }
    }

    fn is_near(&self, point: P2, distance: f32) -> bool {
        let (column, row) = self.cell(point);
        (row - 1..=row + 1).any(|row| {
            (column - 1..=column + 1).any(|column| {
                let cell = self.cells.get(row * self.columns + column);
                let mut points = cell.into_iter().flatten();
                points.any(|other| (*other - point).length() < distance)
            })
        })
    }
}

/// Returns parts of a line with this many steps, where each starts at the end of the last one.
fn part_of_lines(line: &[P2], steps: usize) -> impl Iterator<Item = &[P2]> {
    let starts = (0..line.len() - 1).step_by(steps);
    starts.map(move |start| &line[start..(start + steps + 1).min(line.len())])
}

/// Returns an image with soft waves in the colors of the set. It has only the color of the ground
/// behind the title.
fn waves(world: &World, palette: &Palette, title: Rect, rng: &mut ChaCha20Rng) -> PlacedImage {
    let long = world.width.max(world.height);
    let size = [world.width, world.height].map(|side| ((side / long * 400.) as u32).max(1));
    let (height, bend) = (
        Fbm::<Perlin>::new(rng.random()),
        Fbm::<Perlin>::new(rng.random()),
    );
    let [a, b, c] = palette.art;
    let colors = [c, palette.ground, palette.ground, b, a, palette.ground, c];
    let slope = rng.random_range(-0.5..0.5);
    let image = Image::painted((size[0], size[1]), |x, y| {
        let point = P2::new(x as f32 + 0.5, y as f32 + 0.5) * (long / 400.);
        let (x, y) = (f64::from(x) / 400., f64::from(y) / 400.);
        let moved = y + x * slope + 0.35 * bend.get([x * 1.6, y * 1.6]);
        let value = 0.5 + 0.9 * height.get([x * 0.8, moved * 3.2]);
        let place = value.clamp(0., 0.9999) as f32 * (colors.len() - 1) as f32;
        let (first, part) = (place as usize, place.fract());
        // Mostly one color, with short ways between them.
        let part = ((part - 0.5) * 3. + 0.5).clamp(0., 1.);
        let color = colors[first] + (colors[first + 1] - colors[first]) * part;
        // Some points more, because the points of the image are not those of the picture.
        let away = (distance_to(title, point) - long * 0.025) / (long * 0.08);
        let away = away.clamp(0., 1.);
        palette.ground + (color - palette.ground) * (away * away * (3. - 2. * away))
    });
    image.stretched(world.rect())
}

/// Whether the picture is for the full screen of a phone, such as a short video.
fn is_tall(world: &World) -> bool {
    world.height > world.width * 1.5
}

/// Returns the part of a tall picture that programs for short videos leave free. They have texts at the
/// bottom, buttons at the right and more at the top.
fn safe_space(world: &World) -> Rect {
    Rect {
        bottom_left: P2::new(world.width * 0.08, world.height * 0.27),
        width: world.width * 0.77,
        height: world.height * 0.6,
    }
}

fn is_wide(world: &World) -> bool {
    world.width > world.height * 1.2
}

/// Uses the free space and the large letters of tall pictures, if the texts are not too long for them.
fn with_space<T>(world: &World, place: impl Fn(bool) -> Result<T>) -> Result<T> {
    if is_tall(world)
        && let Ok(placed) = place(true)
    {
        return Ok(placed);
    }
    place(false)
}

/// Returns the side of the squares for `blocks`, how many there are in both directions, and the title
/// beside them. A long title gets more space.
fn grid(
    fonts: &Fonts,
    world: &World,
    basics: &Basics,
    count: usize,
    is_tall: bool,
) -> Result<(f32, usize, usize, Title)> {
    let margin = world.width.min(world.height) * 0.08;
    let is_wide = is_wide(world);
    let (short, long) = match is_wide {
        true => (world.height, world.width),
        false => (world.width, world.height),
    };
    let cell = short / count as f32;
    let most = ((long * 0.55 / cell) as usize).max(1);
    let font = basics.title_font(fonts)?;
    let mut error = None;
    for used in (0..=most).rev() {
        let free = long - cell * used as f32;
        let (width, height) = match is_wide {
            true => (free, world.height),
            false => (world.width, free),
        };
        let space = match is_tall {
            true => {
                let space = safe_space(world);
                let top = (height - margin).min(space.bottom_left.y + space.height);
                Rect {
                    height: top - space.bottom_left.y,
                    ..space
                }
            }
            false => Rect {
                bottom_left: P2::new(margin, margin),
                width: width - 2. * margin,
                height: height - 2. * margin,
            },
        };
        if space.width <= 0. || space.height <= 0. {
            continue;
        }
        let style = TitleStyle {
            vertical: VerticalAlign::Bottom,
            ..basics.style(fonts, world, is_tall)
        };
        match font.title(basics.title, space, &style) {
            Ok(title) => {
                let (columns, rows) = if is_wide {
                    (used, count)
                } else {
                    (count, used)
                };
                return Ok((cell, columns, rows, title));
            }
            Err(e) => error = Some(e),
        }
    }
    Err(error.unwrap_or_else(|| anyhow::anyhow!("the picture is too small for a title")))
}

/// Returns a random shape that fills a square.
fn shape(shapes: Shapes, square: Rect, rng: &mut ChaCha20Rng) -> Vec<PathEvent> {
    let kind = match shapes {
        Shapes::Round => rng.random_range(0..3),
        Shapes::Angular => rng.random_range(3..6),
        Shapes::Mixed => rng.random_range(0..6),
    };
    let turns = rng.random_range(0..4);
    let side = square.width;
    let center = square.bottom_left + V2::new(side, side) / 2.;
    // Places from -1 to 1, turned by a quarter a few times.
    let point = |x: f32, y: f32| {
        let (x, y) = (0..turns).fold((x, y), |(x, y), _| (-y, x));
        center + V2::new(x, y) * side / 2.
    };
    let mut path = Path::builder();
    let polygon = |points: &[(f32, f32)], path: &mut lyon_path::path::Builder| {
        path.begin(point(points[0].0, points[0].1));
        for (x, y) in &points[1..] {
            path.line_to(point(*x, *y));
        }
        path.end(true);
    };
    match kind {
        // A part of a circle: its center, its radius, and how many quarters.
        0..=2 => {
            let ((x, y), radius, quarters) = match kind {
                0 => ((0., 0.), 1., 4),
                1 => ((-1., -1.), 2., 1),
                _ => ((0., -1.), 1., 2),
            };
            const LENGTH: f32 = 0.5522848;
            let place = |angle: f32| (x + radius * angle.cos(), y + radius * angle.sin());
            let along = |angle: f32| {
                let length = radius * LENGTH;
                (-angle.sin() * length, angle.cos() * length)
            };
            let first = place(0.);
            path.begin(point(first.0, first.1));
            for quarter in 0..quarters {
                let (a, b) = (quarter as f32 * PI / 2., (quarter + 1) as f32 * PI / 2.);
                let ((ax, ay), (bx, by)) = (place(a), place(b));
                let ((adx, ady), (bdx, bdy)) = (along(a), along(b));
                path.cubic_bezier_to(
                    point(ax + adx, ay + ady),
                    point(bx - bdx, by - bdy),
                    point(bx, by),
                );
            }
            if quarters == 1 {
                path.line_to(point(x, y));
            }
            path.end(true);
        }
        3 => polygon(&[(-1., -1.), (1., -1.), (-1., 1.)], &mut path),
        4 => polygon(&[(0., -1.), (1., 0.), (0., 1.), (-1., 0.)], &mut path),
        _ => polygon(&[(-1., -1.), (1., -1.), (1., 0.), (-1., 0.)], &mut path),
    }
    path.build().iter().collect()
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::{Limits, Picture, RecipeOptions, SvgOptions};

    const STYLES: [&str; 7] = [
        "rings", "field", "strokes", "blocks", "layers", "print", "network",
    ];

    fn paint(recipe: &str) -> Result<Picture> {
        let font = include_bytes!("../../examples/docs_text/InstrumentSans.ttf");
        let font = Font::from_bytes(&font[..])?;
        let photos = |name: &str| match name {
            "link" => Image::linked("/photo.jpg", (1200, 800)),
            "dot" => Ok(Image::painted((1, 1), |_, _| hex(0x336699))),
            "half" => {
                let mut file = std::io::Cursor::new(vec![]);
                let pixel = |x, _| image::Rgba([230, 40, 40, if x < 60 { 255 } else { 0 }]);
                image::RgbaImage::from_fn(120, 63, pixel)
                    .write_to(&mut file, image::ImageFormat::Png)?;
                Image::from_bytes(file.into_inner())
            }
            _ => Image::from_bytes(&include_bytes!("../../examples/photos/vegetables.jpg")[..]),
        };
        let options = RecipeOptions {
            photos: &photos,
            ..RecipeOptions::default()
        };
        all(&font).paint(recipe, &options)
    }

    #[test]
    fn styles_have_few_parameters() {
        let counts = [
            Rings::parameters().len(),
            Field::parameters().len(),
            Strokes::parameters().len(),
            Blocks::parameters().len(),
        ];
        assert!(counts.iter().all(|count| *count <= 11), "{:?}", counts);
    }

    #[test]
    fn pictures_say_what_they_show() {
        for style in STYLES {
            let text = |lines: &str| {
                let picture = paint(&format!("style: {}\n{}", style, lines)).unwrap();
                picture.description().unwrap().to_string()
            };
            let plain = text("title: Wind\nnote: Jo");
            assert!(plain.starts_with("“Wind – Jo”, with "), "{}", plain);
            assert!(!plain.contains("photo"), "{}", plain);
            assert!(text("title: Wind\nphoto: dot").contains("a photo and "));
            assert!(text("title:").starts_with("A picture with "));
            assert_eq!(text("description: A market"), "A market");
        }
        let picture = paint("style: blocks\ntitle: A & B").unwrap();
        let svg = picture.svg(&SvgOptions::new("a")).unwrap();
        assert!(svg.contains("<title id=\"a-title\">“A &amp; B”, with "));
        let options = SvgOptions {
            description: Some("Shapes".to_string()),
            ..SvgOptions::new("a")
        };
        assert!(!picture.svg(&options).unwrap().contains("<title"));
    }

    #[test]
    fn all_styles_have_the_same_presets() {
        for style in STYLES {
            for preset in ["calm", "bold", "fine"] {
                for photo in ["", "market"] {
                    let recipe = format!("style: {}\npreset: {}\nphoto: {}", style, preset, photo);
                    assert!(paint(&recipe).is_ok(), "{}", recipe);
                }
            }
            let wrong = paint(&format!("style: {}\npreset: loud", style));
            let wrong = wrong.err().unwrap().to_string();
            assert!(
                wrong.contains("line 2") && wrong.contains("calm, bold, fine"),
                "{}",
                wrong
            );
        }
    }

    #[test]
    fn thickness_changes_the_lines() {
        for style in ["rings", "field", "strokes"] {
            let widest = |thickness| {
                let picture = paint(&format!(
                    "style: {}\nseed: 1\nthickness: {}",
                    style, thickness
                ));
                let picture = picture.unwrap();
                let elements = picture.canvas().elements().iter();
                let widths = elements.filter_map(|element| match element.raster_method {
                    crate::element::Method::Stroke(line) => Some(line.width),
                    _ => None,
                });
                widths.fold(0., f32::max)
            };
            assert!(
                widest(0.5) < widest(1.) && widest(1.) < widest(3.),
                "{}",
                style
            );
        }
    }

    #[test]
    fn authors_can_set_the_place_of_the_title() {
        let third = |place: f32, length: f32| (place / length * 3.) as usize;
        for style in ["rings", "field", "strokes", "print", "network"] {
            for photo in ["", "photo: market"] {
                for (place, column, row) in [
                    ("top-left", 0, 2),
                    ("top-right", 2, 2),
                    ("center", 1, 1),
                    ("bottom-right", 2, 0),
                ] {
                    let recipe = format!("style: {style}\ntitle: Go\nplace: {place}\n{photo}");
                    let picture = paint(&recipe).unwrap();
                    let letters = &picture.canvas().elements().last().unwrap().path;
                    let bounds = Rect::extent(letters.iter().map(|event| event.to()));
                    let middle = bounds.bottom_left + V2::new(bounds.width, bounds.height) / 2.;
                    let found = (third(middle.x, 1200.), third(middle.y, 630.));
                    assert_eq!(found, (column, row), "{} {} {}", style, place, photo);
                }
            }
        }
    }

    #[test]
    fn bold_titles_have_thicker_letters() {
        // With a photo, the title gets its place in another way, which is the same for all styles.
        let photo = "rings\nphoto: market";
        for style in STYLES.into_iter().chain([photo]) {
            let svg = |weight| {
                let recipe = format!("style: {style}\nseed: 1\ntitle: Wind\n{weight}");
                let options = SvgOptions {
                    limit: usize::MAX,
                    ..SvgOptions::new("a")
                };
                paint(&recipe).unwrap().svg(&options).unwrap()
            };
            let normal = svg("");
            assert!(normal == svg("weight: normal"), "{}", style);
            assert!(normal != svg("weight: bold"), "{}", style);
        }
    }

    /// Programs for short videos cover the lower part, the right side and the top.
    #[test]
    fn titles_of_tall_pictures_are_in_the_middle() {
        for style in STYLES {
            for photo in ["", "market"] {
                for title in [
                    "Wind",
                    "Why every harbor counts its boats after the first night",
                ] {
                    let size = "width: 1080\nheight: 1920\nnote: Part 1";
                    let recipe = format!(
                        "style: {}\ntitle: {}\nphoto: {}\n{}",
                        style, title, photo, size
                    );
                    let picture = paint(&recipe).unwrap();
                    let letters = &picture.canvas().elements().last().unwrap().path;
                    let points = letters.iter().map(|event| event.to());
                    let bounds = Rect::extent(points);
                    let (low, left) = (bounds.bottom_left.y, bounds.bottom_left.x);
                    assert!(
                        low > 480. && low + bounds.height < 1700.,
                        "{}: {:?}",
                        recipe,
                        bounds
                    );
                    assert!(
                        left > 60. && left + bounds.width < 940.,
                        "{}: {:?}",
                        recipe,
                        bounds
                    );
                }
            }
        }
    }

    /// Such texts have less space in the middle of a tall picture.
    #[test]
    fn tall_pictures_can_have_long_texts() {
        let title = "What we learned when we moved our whole workshop to a small town by the sea and \
                     stayed there for a year, and then for one more";
        for style in STYLES {
            for text in [
                format!("title: {}", title),
                "title: Rechtsschutzversicherungen".to_string(),
                "title: Wind\nnote: A story of seven people, two boats and a very long night at sea"
                    .to_string(),
            ] {
                let recipe = format!("style: {}\n{}\nwidth: 1080\nheight: 1920", style, text);
                assert!(paint(&recipe).is_ok(), "{}", recipe);
            }
        }
    }

    #[test]
    fn thick_lines_stay_away_from_the_title() {
        let title = "What we learned when we moved our whole workshop to a small town by the sea and \
                     stayed there for a year, and then for one more, because the boats and the people \
                     of the harbor were good to us";
        for photo in ["", "market"] {
            let look = "lines: 20\nthickness: 3\nwidth: 1000\nheight: 1000";
            let recipe = format!("style: field\ntitle: {}\nphoto: {}\n{}", title, photo, look);
            let picture = paint(&recipe).unwrap();
            let elements = picture.canvas().elements();
            let letters = &elements.last().unwrap().path;
            let letters: Vec<P2> = letters.iter().map(|event| event.to()).collect();
            let mut widest = 0_f32;
            for element in elements {
                let crate::element::Method::Stroke(line) = &element.raster_method else {
                    continue;
                };
                widest = widest.max(line.width);
                for point in element.path.iter().map(|event| event.to()) {
                    let is_near = |letter: &P2| (*letter - point).length() < line.width / 2.;
                    assert!(!letters.iter().any(is_near), "{:?}", point);
                }
            }
            assert!(widest > 80., "{}", widest);
        }
    }

    #[test]
    fn the_same_recipe_gives_the_same_picture() {
        for style in STYLES {
            let svg = |seed: u32| {
                let picture = paint(&format!("style: {}\ntitle: Wind\nseed: {}", style, seed));
                let options = SvgOptions {
                    limit: usize::MAX,
                    ..SvgOptions::new("a")
                };
                picture.unwrap().svg(&options).unwrap()
            };
            assert_eq!(svg(1), svg(1));
            assert_ne!(svg(1), svg(2));
        }
    }

    #[test]
    fn unusual_values_give_a_picture() {
        for style in STYLES {
            for lines in [
                "title:",
                "title:\nphoto: dot",
                "title:\nnote: Jo",
                "title: Wind\nphoto: dot",
                "title: Donaudampfschifffahrtsgesellschaft",
                "title: Wind\nwidth: 400\nheight: 1600",
                "title: Wind\nwidth: 1600\nheight: 300",
                "title: Wind\nwidth: 12\nheight: 6",
                "title: Wind\nwidth: 4000\nheight: 2100\nphoto: market",
                "title: Wind\ncolor: \"#000000\"\ncolors: color",
                "title: Wind\ncolor: \"#ffffff\"\ncolors: soft",
            ] {
                let picture = paint(&format!("style: {}\n{}", style, lines));
                assert!(
                    picture.is_ok(),
                    "{} {:?}: {:#}",
                    style,
                    lines,
                    picture.err().unwrap()
                );
            }
        }
    }

    #[test]
    fn links_give_a_picture_or_a_clear_error() {
        for (style, is_possible) in STYLES
            .into_iter()
            .zip([true, false, false, true, true, false, false])
        {
            let picture = paint(&format!("style: {}\ntitle: Wind\nphoto: link", style));
            match picture {
                Ok(_) => assert!(is_possible, "{}", style),
                Err(e) => {
                    let e = e.to_string();
                    assert!(
                        !is_possible && e.contains("only a link"),
                        "{}: {}",
                        style,
                        e
                    );
                }
            }
        }
    }

    #[test]
    fn long_pictures_give_a_clear_error() {
        for style in STYLES {
            for size in ["width: 100000\nheight: 10", "width: 1\nheight: 100000"] {
                let picture = paint(&format!("style: {}\ntitle:\n{}", style, size));
                let error = picture.err().unwrap().to_string();
                assert!(error.contains("10 times"), "{}: {}", style, error);
            }
        }
    }

    #[test]
    fn transparent_parts_of_a_photo_have_no_lines() {
        let picture = paint("style: field\ntitle:\nphoto: half").unwrap();
        let elements = &picture.canvas().elements()[1..];
        let is_black = |element: &&crate::element::Element| element.color.red < 0.1;
        assert!(elements.len() > 1000);
        assert_eq!(elements.iter().filter(is_black).count(), 0);
    }

    /// Half of the photo is transparent, so there is only paper.
    #[test]
    fn transparent_parts_of_a_photo_have_no_dots() {
        // `network` has a dark copy of the photo below its points.
        for (style, below) in [("print", 1), ("network", 2)] {
            let picture = paint(&format!("style: {}\ntitle:\nphoto: half", style)).unwrap();
            let world = picture.world();
            for element in &picture.canvas().elements()[below..] {
                let mut points = element.path.iter().map(|event| event.to());
                assert!(
                    points.all(|point| point.x < world.width * 0.55),
                    "{}",
                    style
                );
            }
        }
    }

    /// Without the pixels of a photo, an SVG file is the only possibility.
    #[test]
    fn layers_are_small_as_svg() {
        for lines in ["", "photo: link", "layers: 10\nrough: 1"] {
            let picture = paint(&format!("style: layers\n{}", lines)).unwrap();
            let svg = picture.svg(&crate::SvgOptions::new("a"));
            assert!(svg.is_ok(), "{}: {:?}", lines, svg.err());
        }
    }

    #[test]
    fn blocks_always_show_the_photo() {
        let font = include_bytes!("../../examples/docs_text/InstrumentSans.ttf");
        let font = Font::from_bytes(&font[..]).unwrap();
        for seed in 0..100 {
            let look = Blocks {
                rows: 2,
                photo: Photo::named("a"),
                ..Blocks::from_values(
                    &Blocks::parameters()
                        .into_iter()
                        .map(|p| p.default)
                        .collect::<Vec<_>>(),
                )
            };
            let picture = Picture::paint(World::new(500., 500., seed), 0, |world, rng| {
                let mut look = look.clone();
                look.photo
                    .load(|_| Ok(Image::painted((2, 2), |_, _| hex(0x336699))))?;
                blocks(&Fonts::from(&font), world, look, rng)
            });
            let picture = picture.unwrap();
            let is_photo =
                |e: &crate::element::Element| matches!(e.brush, crate::element::Brush::Image(_));
            assert!(picture.canvas().elements().iter().any(is_photo), "{}", seed);
        }
    }

    /// The same picture in other units.
    #[test]
    fn units_do_not_change_the_lines() {
        let font = include_bytes!("../../examples/docs_text/InstrumentSans.ttf");
        let font = Font::from_bytes(&font[..]).unwrap();
        let count = |size, scale| {
            let options = RecipeOptions {
                size,
                scale,
                ..RecipeOptions::default()
            };
            let picture = all(&font).paint("style: field\ntitle: Wind", &options);
            picture.unwrap().canvas().elements().len() as f32
        };
        let (large, small) = (count((1200., 630.), 1.), count((12., 6.3), 100.));
        assert!((large - small).abs() < large * 0.05, "{} {}", large, small);
    }

    /// The most that a recipe can ask for stays within the limits for web pages.
    #[test]
    fn styles_stay_within_the_limits() {
        for lines in [
            "style: rings\nrings: 160\ngaps: 0",
            "style: strokes\nmark: lines\nthickness: 0.5\ndetail: 1\nphoto: market",
            "style: field\nlines: 160\nphoto: market",
            "style: field\nlines: 160\nbend: 1",
            "style: field\nlines: 160\nphoto: market\nwidth: 4000\nheight: 400",
            "style: strokes\ndetail: 1\nphoto: market",
            "style: strokes\ndetail: 1\nmark: lines\nphoto: market",
            "style: strokes\ndetail: 1\nmark: dots\nphoto: market",
            "style: blocks\nrows: 8\nphoto: market",
            "style: layers\nlayers: 10\nrough: 1\nwidth: 4000\nheight: 400",
            "style: print\ndots: 160\nphoto: market",
            "style: print\ndots: 160\nphoto: market\nwidth: 4000\nheight: 400",
            "style: network\npoints: 2000\nlinks: 6\nphoto: market",
        ] {
            let picture = paint(&match lines.contains("width") {
                true => lines.to_string(),
                false => format!("{}\nwidth: 1000\nheight: 1000", lines),
            });
            let picture = picture.map_err(|e| format!("{}: {:#}", lines, e)).unwrap();
            assert!(picture.canvas().elements().len() < Limits::default().paths);
        }
    }

    #[test]
    fn titles_can_be_read_on_every_ground() {
        for red in (0..=255).step_by(15) {
            for green in (0..=255).step_by(15) {
                for blue in (0..=255).step_by(51) {
                    let (ground, ink) = readable(hex(red << 16 | green << 8 | blue));
                    let contrast = contrast(ground, ink);
                    assert!(
                        contrast >= CONTRAST,
                        "{} {} {}: {}",
                        red,
                        green,
                        blue,
                        contrast
                    );
                }
            }
        }
    }
}
