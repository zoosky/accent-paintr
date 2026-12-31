//! Hills of cut paper, one behind the other.

use super::*;
use crate::Gradient;
use noise::MultiFractal;
use palette::Oklab;

/// The steps of a soft shadow.
const SHADOWS: usize = 8;

parameters! {
    /// The parameters of [`layers`].
    Layers {
        /// How many hills there are, one behind the other
        #[parameter(default = 5, min = 2, max = 10)]
        pub layers: u32,
        /// How rough the hills are
        #[parameter(default = 0.4, min = 0., max = 1.)]
        pub rough: f32,
    }
}

/// Hills of cut paper with soft shadows. The title is on the first one, and a photo is the sky.
pub fn layers(
    fonts: &Fonts,
    world: World,
    look: Layers,
    rng: &mut ChaCha20Rng,
) -> Result<impl FnMut(Context, &mut Canvas) + use<>> {
    check_proportions(&world)?;
    let basics = look.basics();
    let mut palette = Palette::new(&basics, Colors::Night);
    let mut color = look.color;
    if let (Some(photo), Colors::Auto) = (basics.photo, look.colors) {
        // An image that is only a link has no colors.
        let colors = photo.colors(6).unwrap_or_default();
        color = strongest(colors).unwrap_or(color);
        (palette.ground, palette.ink) = readable(tone(color, 0.2, 0.6, 0.));
    }
    let is_dark = contrast(palette.ink, hex(0x000000)) > 4.5;
    let (far, sky, sun) = match is_dark {
        true => (
            tone(color, 0.68, 0.75, 15.),
            [tone(color, 0.5, 0.7, -20.), tone(color, 0.87, 0.6, 35.)],
            tone(color, 0.96, 0.3, 40.),
        ),
        // Like a paper theater, which is darker at the back.
        false => (
            tone(color, 0.58, 0.8, 10.),
            [tone(color, 0.32, 0.6, -10.), tone(color, 0.52, 0.8, 25.)],
            tone(color, 0.93, 0.35, 40.),
        ),
    };

    let title = with_space(&world, |is_tall| low_title(fonts, &world, &basics, is_tall))?;
    let (width, height) = (world.width, world.height);
    let short = width.min(height);
    let bounds = title.bounds();
    let peak = bounds.bottom_left.y + bounds.height + title.size() * 0.6;
    let peak = peak.max(height * 0.2);
    let right = bounds.bottom_left.x + bounds.width + title.size() * 0.6;
    // The first hill goes down beside the title.
    let valley = peak * 0.5;
    let horizon = height * if basics.photo.is_some() { 0.6 } else { 0.72 };
    let horizon = horizon.max(peak + height * 0.05);
    let rise = (short * (0.06 + 0.2 * look.rough)).min((height * 0.97 - horizon).max(short * 0.01));
    let count = look.layers as usize;

    // From the first hill to the last one.
    let mut hills: Vec<Vec<P2>> = vec![];
    for i in 0..count {
        let noise = Fbm::<Perlin>::new(rng.random()).set_octaves(1 + (look.rough * 4.) as usize);
        let far = i as f32 / (count - 1) as f32;
        let steps = (width / short * 45.) as usize;
        let points = (0..=steps).map(|step| {
            let x = width * step as f32 / steps as f32;
            let place = [f64::from(x / short) * 1.3, 0.5];
            // Soft limits, because hills have no flat tops.
            let wave = (noise.get(place) as f32 * 1.6).tanh();
            let y = if i == 0 {
                let down = ((x - right) / (width - right).max(short * 0.3)).clamp(0., 1.);
                let down = down * down * (3. - 2. * down);
                // Never below the top of the title.
                peak + (valley - peak) * down + rise * 0.3 * (wave + 1.)
            } else {
                valley + (horizon - valley) * far + rise * wave
            };
            P2::new(x, y)
        });
        hills.push(points.collect());
    }
    let lowest = |hill: &[P2]| hill.iter().map(|p| p.y).fold(f32::MAX, f32::min);
    let bottom = lowest(&hills[count - 1]).clamp(0., height * 0.96);
    let photo = basics.photo.map(|photo| {
        let photo = match look.colors {
            Colors::Auto => photo.clone(),
            _ => palette.duotone(photo),
        };
        photo.covering(Rect {
            bottom_left: P2::new(0., bottom),
            width,
            height: height - bottom,
        })
    });
    let radius = short * rng.random_range(0.09..0.15);
    let sun_at = P2::new(
        width * rng.random_range(0.55..0.85),
        (horizon + radius * rng.random_range(0.6..1.6)).min(height - radius * 1.3),
    );
    let sky = Gradient::linear(P2::new(0., height), P2::new(0., bottom))
        .color(0., sky[0])
        .color(1., sky[1]);
    let ground = palette.ground;
    let colors: Vec<_> = (0..count)
        .map(|i| between(ground, far, i as f32 / (count - 1) as f32))
        .collect();

    let layout = Layout {
        title,
        ink: palette.ink,
        shade: None,
    };
    let text = basics.describe("hills of cut paper, one behind the other");
    Ok(move |_: Context, canvas: &mut Canvas| {
        canvas.set_description(&text);
        paint_ground(canvas, &world, None, ground, None);
        match &photo {
            Some(photo) => {
                canvas.set_image(photo);
                canvas.paint(crate::Filled(photo_space(&world, bottom)));
            }
            None => {
                canvas.set_gradient(&sky);
                canvas.paint(crate::Filled(world));
                canvas.set_color(sun);
                canvas.paint(crate::Filled(crate::Ellipse::circle(sun_at, radius)));
            }
        }
        for (points, color) in hills.iter().zip(&colors).rev() {
            // Copies of the hill that are a bit higher, and so soft together. The hill covers the rest.
            for step in (1..=SHADOWS).rev() {
                let size = step as f32 / SHADOWS as f32;
                canvas.set_color_alpha(hex(0x000000), 0.034);
                hill(canvas, points, width, short * 0.03 * size * size);
            }
            canvas.set_color(*color);
            hill(canvas, points, width, 0.);
        }
        layout.paint(canvas);
    })
}

/// Fills a hill below a soft curve near the points, moved up by some distance.
fn hill(canvas: &mut Canvas, points: &[P2], width: f32, up: f32) {
    let up = V2::new(0., up);
    canvas.move_to(points[0] + up);
    for ends in points[1..].windows(2) {
        canvas.quadratic_to(ends[0] + up, ends[0].lerp(ends[1], 0.5) + up);
    }
    canvas.line_to(points[points.len() - 1] + up);
    canvas.line_to(P2::new(width, 0.));
    canvas.line_to(P2::new(0., 0.));
    canvas.close_path();
    canvas.fill();
}

/// Returns the part of the picture above a height.
fn photo_space(world: &World, bottom: f32) -> Rect {
    Rect {
        bottom_left: P2::new(0., bottom),
        width: world.width,
        height: world.height - bottom,
    }
}

/// Returns a title in the lower half, so that there is a sky above it. A long one needs more.
fn low_title(fonts: &Fonts, world: &World, basics: &Basics, is_tall: bool) -> Result<Title> {
    let margin = world.width.min(world.height) * 0.08;
    let inner = match is_tall {
        true => safe_space(world),
        false => Rect {
            bottom_left: P2::new(margin, margin),
            width: world.width - 2. * margin,
            height: world.height - 2. * margin,
        },
    };
    let style = TitleStyle {
        vertical: VerticalAlign::Bottom,
        ..basics.style(fonts, world, is_tall)
    };
    let low = Rect {
        height: inner.height * 0.5,
        width: inner.width * if is_wide(world) { 0.75 } else { 1. },
        ..inner
    };
    let font = basics.title_font(fonts)?;
    let title = |space| font.title(basics.title, space, &style);
    title(low).or_else(|_| title(inner))
}

/// Returns a color between two others.
pub(super) fn between(a: LinSrgb, b: LinSrgb, part: f32) -> LinSrgb {
    let [a, b] = [a, b].map(Oklab::from_color_unclamped);
    (a + (b - a) * part).into_color()
}
