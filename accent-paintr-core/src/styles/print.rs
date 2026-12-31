//! Dots of two inks, like an old print.

use super::*;
use crate::BlendMode;

/// The most dots of an ink.
const MOST_DOTS: f32 = 30_000.;

parameters! {
    /// The parameters of [`print`].
    Print {
        /// Where the title is
        #[parameter(default = Place::Auto)]
        pub place: Place,
        /// How many dots fit side by side
        #[parameter(default = 80, min = 20, max = 160)]
        pub dots: u32,
        /// How far the second ink is from its right place
        #[parameter(default = 0.4, min = 0., max = 1.)]
        pub shift: f32,
    }
}

/// Dots of two inks around the title, like an old print. With a photo, they show it.
pub fn print(
    fonts: &Fonts,
    world: World,
    look: Print,
    rng: &mut ChaCha20Rng,
) -> Result<impl FnMut(Context, &mut Canvas) + use<>> {
    check_proportions(&world)?;
    let basics = Basics {
        // The photo has the two inks, whichever set it is.
        colors: match look.colors {
            Colors::Auto => Colors::Paper,
            colors => colors,
        },
        place: look.place,
        ..look.basics()
    };
    let palette = Palette::new(&basics, Colors::Paper);
    let photo = basics.photo.map(|photo| photo.covering(world.rect()));
    if let Some(photo) = &photo {
        photo.image.check_pixels()?;
    }
    let plain = Layout::new(fonts, &world, &basics, None, &palette)?;
    let layout = match &photo {
        Some(photo) => Layout {
            title: Layout::new(fonts, &world, &basics, Some(photo), &palette)?.title,
            ..plain
        },
        None => plain,
    };
    let short = world.width.min(world.height);
    let cell = (short / look.dots as f32).max((world.width * world.height / MOST_DOTS).sqrt());
    let quiet = Quiet::new(&layout.title);
    let pad = layout.title.size() * 0.3;

    // On paper, inks get darker where they lie on each other. On a dark ground, they get brighter.
    let is_dark = contrast(palette.ink, hex(0x000000)) > 4.5;
    let (inks, blend) = match (basics.colors, is_dark) {
        (Colors::Color, _) => ([palette.art[0], palette.art[2]], BlendMode::Normal),
        (_, true) => ([palette.art[0], palette.art[1]], BlendMode::Screen),
        (_, false) => ([palette.art[0], palette.art[2]], BlendMode::Multiply),
    };
    let center = beside(&world, &layout.title);
    let motif = Motif::new(&world, center, rng);
    let photo = photo.map(|photo| Tones::new(photo.shrunken(1.5 / cell), &world));
    // How much of the paper an ink covers.
    let share = |ink: usize, point: P2| match &photo {
        Some(photo) => photo.share(ink, point, blend),
        None => motif.share(ink, point),
    };
    let away = V2::from_angle_and_length(
        crate::Angle::radians(rng.random_range(0.0..TAU)),
        short * 0.02 * look.shift,
    );
    let dots = [0, 1].map(|ink| {
        // Different angles, so that the inks make no stripes together.
        let angle = [PI / 12., PI / 4.][ink];
        let (x, y) = (
            V2::new(angle.cos(), angle.sin()),
            V2::new(-angle.sin(), angle.cos()),
        );
        let count = (world.width.hypot(world.height) / 2. / cell).ceil() as i32 + 1;
        let mut path = Path::builder();
        for (i, j) in (-count..=count).flat_map(|i| (-count..=count).map(move |j| (i, j))) {
            let place = world.center() + (x * i as f32 + y * j as f32) * cell;
            let point = place + away * ink as f32;
            if !is_near(&world, point, cell) {
                continue;
            }
            let distance = quiet.distance(point) - pad - cell * 0.75;
            let part = (distance / (short * 0.1)).clamp(0., 1.);
            // Dots do not cover everything before they are a bit larger than their cell.
            let share = share(ink, place).clamp(0., 1.) * part * (2. - part);
            let radius = cell * 0.72 * share.sqrt();
            if radius > cell * 0.1 {
                circle(&mut path, point, radius);
            }
        }
        path.build()
    });

    let text = basics.describe("dots of two inks, like an old print");
    let ground = palette.ground;
    Ok(move |_: Context, canvas: &mut Canvas| {
        canvas.set_description(&text);
        paint_ground(canvas, &world, None, ground, None);
        canvas.set_blend_mode(blend);
        for (path, ink) in dots.iter().zip(inks) {
            canvas.set_color(ink);
            canvas.paint(crate::Filled(Joined(path.iter())));
        }
        canvas.set_blend_mode(BlendMode::Normal);
        layout.paint(canvas);
    })
}

fn circle(path: &mut lyon_path::path::Builder, center: P2, radius: f32) {
    // The usual distance for a quarter of a circle.
    let handle = radius * 0.5523;
    let point = |x: f32, y: f32| center + V2::new(x, y);
    path.begin(point(radius, 0.));
    for (x, y) in [(1., 0.), (0., 1.), (-1., 0.), (0., -1.)] {
        let (next_x, next_y) = (-y, x);
        path.cubic_bezier_to(
            point(x * radius + next_x * handle, y * radius + next_y * handle),
            point(next_x * radius + x * handle, next_y * radius + y * handle),
            point(next_x * radius, next_y * radius),
        );
    }
    path.end(true);
}

/// What the dots show without a photo: a ball beside the title, and waves.
struct Motif {
    center: P2,
    radius: f32,
    light: V2,
    size: f32,
    noise: Perlin,
}

impl Motif {
    fn new(world: &World, center: P2, rng: &mut ChaCha20Rng) -> Self {
        let short = world.width.min(world.height);
        Self {
            center,
            radius: short * rng.random_range(0.32..0.46),
            light: V2::from_angle_and_length(crate::Angle::radians(rng.random_range(0.0..TAU)), 1.),
            size: short,
            noise: Perlin::new(rng.random()),
        }
    }

    fn share(&self, ink: usize, point: P2) -> f32 {
        let from = (point - self.center) / self.radius;
        if ink == 0 {
            return match from.length() < 1. {
                true => 0.55 + 0.5 * from.dot(self.light),
                false => 0.,
            };
        }
        let place = [point.x / self.size, point.y / self.size].map(|x| f64::from(x) * 1.1);
        let height = self.noise.get(place) as f32 * 2.2 + from.dot(self.light) * 0.25;
        let wave = 0.5 + 0.5 * (height * TAU).sin();
        wave * wave * 0.6
    }
}

/// The brightness of a photo, from its darkest to its brightest parts.
struct Tones {
    photo: PlacedImage,
    dark: f32,
    bright: f32,
}

impl Tones {
    fn new(photo: PlacedImage, world: &World) -> Self {
        let places = (0..64 * 64).map(|i| {
            let (x, y) = ((i % 64) as f32 + 0.5, (i / 64) as f32 + 0.5);
            P2::new(x / 64. * world.width, y / 64. * world.height)
        });
        let mut found: Vec<_> = places.filter_map(|p| lightness(&photo, p)).collect();
        found.sort_by(f32::total_cmp);
        let at = |part: f32| {
            let place = (found.len() as f32 * part) as usize;
            found.get(place).copied().unwrap_or(0.5)
        };
        let (dark, bright) = (at(0.03), at(0.97));
        // A photo with only one color has no more details.
        let middle = (dark + bright) / 2.;
        Self {
            dark: dark.min(middle - 0.1),
            bright: bright.max(middle + 0.1),
            photo,
        }
    }

    fn share(&self, ink: usize, point: P2, blend: BlendMode) -> f32 {
        // Dots outside of the picture are partly in it.
        let Rect {
            bottom_left: from,
            width,
            height,
        } = self.photo.rect;
        let inside = |place: f32, from: f32, side: f32| {
            place.clamp(from + side * 0.001, from + side * 0.999)
        };
        let point = P2::new(
            inside(point.x, from.x, width),
            inside(point.y, from.y, height),
        );
        let Some(lightness) = lightness(&self.photo, point) else {
            return 0.;
        };
        let bright = ((lightness - self.dark) / (self.bright - self.dark)).clamp(0., 1.);
        let from = |start: f32, value: f32| ((value - start) / (1. - start)).max(0.);
        match (blend, ink) {
            // The first ink is for the bright parts, and the second one for the dark ones.
            (BlendMode::Normal, 0) => from(0.45, bright),
            (BlendMode::Normal, _) => from(0.45, 1. - bright),
            (BlendMode::Screen, 0) => bright,
            (BlendMode::Screen, _) => from(0.5, bright),
            (_, 0) => 1. - bright,
            (_, _) => from(0.4, 1. - bright),
        }
    }
}

/// Returns how bright a photo looks at a point, or nothing where it is transparent.
pub(super) fn lightness(photo: &PlacedImage, point: P2) -> Option<f32> {
    let color = photo.color_at(point).filter(|color| color.alpha >= 0.5)?;
    let color = LinSrgb::new(color.red, color.green, color.blue);
    Some(palette::Oklab::from_color_unclamped(color).l)
}
