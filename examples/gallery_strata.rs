//! Strata: islands cut into layers of rock, with contour lines around them.
//!
//! Run with `cargo run --release --example gallery_strata`. Use `--seed` for another picture.

use accent_paintr::prelude::*;

const VERTICES: usize = 360;

struct Island {
    contours: Vec<Polygon>,
    layers: Vec<(Polygon, LinSrgb)>,
}

fn rgb(hex: u32) -> LinSrgb {
    let channel = |shift: u32| ((hex >> shift) & 255) as f32 / 255.;
    palette::Srgb::new(channel(16), channel(8), channel(0)).into_linear()
}

/// A shape around `center` whose radius follows the noise. A larger `spread` gives a smoother,
/// wider shape.
fn coast(center: P2, radius: f32, spread: f32, fbm: &Fbm<Perlin>) -> Polygon {
    (0..VERTICES)
        .map(|i| {
            let angle = i as f32 / VERTICES as f32 * 2. * PI;
            let direction = V2::new(angle.cos(), angle.sin());
            let sample = P3::new(
                direction.x * 0.9 + center.x,
                direction.y * 0.9 + center.y,
                spread * 0.35,
            );
            let bumps = fbm.noise(sample) * 0.75 / (1. + spread);
            center + direction * radius * (1. + spread + bumps)
        })
        .collect()
}

/// Keeps the part of the polygon on the side of the line through `origin` that `normal` points to.
fn cut(polygon: &Polygon, origin: P2, normal: V2) -> Polygon {
    let side = |p: P2| (p - origin).dot(normal);
    let next = polygon.vertices().skip(1).chain(polygon.vertices().take(1));
    let mut kept = vec![];
    for (a, b) in polygon.vertices().zip(next) {
        let (from, to) = (side(a), side(b));
        if from >= 0. {
            kept.push(a);
        }
        if (from >= 0.) != (to >= 0.) {
            kept.push(a + (b - a) * (from / (from - to)));
        }
    }
    kept.into_iter().collect()
}

fn island(center: P2, radius: f32, fbm: &Fbm<Perlin>, rng: &mut ChaCha20Rng) -> Island {
    let colors = [
        rgb(0x1f3a4d),
        rgb(0x2f6f73),
        rgb(0x7fb5a0),
        rgb(0xe9c46a),
        rgb(0xe08e45),
        rgb(0xc8553d),
        rgb(0x7a2e3a),
        rgb(0xf3dfc1),
    ];
    let shape = coast(center, radius, 0., fbm);

    let tilt = rng.random_range(-0.35f32..0.35);
    let up = V2::new(tilt.sin(), tilt.cos());
    let mut layers = vec![];
    let mut height = -radius * 2.;
    let mut previous = colors.len();
    while height < radius * 2. {
        let thickness = radius * rng.random_range(0.07..0.3);
        let mut color = rng.random_range(0..colors.len());
        if color == previous {
            color = (color + 1) % colors.len();
        }
        previous = color;
        let above = cut(&shape, center + up * height, up);
        // Overlap the next layer a little, so that no background shows between them.
        let end = height + thickness + radius * 0.004;
        let layer = cut(&above, center + up * end, up * -1.);
        if layer.vertices().count() > 2 {
            layers.push((layer, colors[color]));
        }
        height += thickness;
    }

    let contours = (1..=9)
        .map(|i| coast(center, radius, i as f32 * 0.085, fbm))
        .collect();
    Island { contours, layers }
}

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, world, rng| {
        let fbm = Fbm::<Perlin>::new(rng.random());
        let unit = world.width.min(world.height);

        // Place large islands first, then fill the gaps with smaller ones.
        let mut places: Vec<(P2, f32)> = vec![];
        for attempt in 0..4000 {
            let shrink = 1. - attempt as f32 / 4000.;
            let radius = unit * (0.022 + 0.15 * shrink * shrink * rng.random_range(0.6..1.));
            let margin = unit * 0.06 + radius * 1.35;
            let center = P2::new(
                rng.random_range(margin..world.width - margin),
                rng.random_range(margin..world.height - margin),
            );
            let free = places
                .iter()
                .all(|(p, r)| (*p - center).length() > (r + radius) * 1.5 + unit * 0.012);
            if free {
                places.push((center, radius));
            }
        }
        let islands: Vec<Island> = places
            .into_iter()
            .map(|(center, radius)| island(center, radius, &fbm, rng))
            .collect();

        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(rgb(0xf4ecdd));
            canvas.paint(Filled(ctx.world));

            for island in &islands {
                for (i, contour) in island.contours.iter().enumerate() {
                    canvas.set_color_alpha(rgb(0x2f6f73), 0.6 - 0.055 * i as f32);
                    canvas.paint(Stroked {
                        element: contour,
                        width: unit * 0.0012,
                    });
                }
            }
            for (layer, color) in islands.iter().flat_map(|island| &island.layers) {
                canvas.set_color(*color);
                canvas.paint(Filled(layer));
            }
        })
    })
}
