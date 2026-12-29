//! Code from `docs/content/posts/parameters/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --example docs_parameters`.

use accent_paintr::prelude::*;

#[derive(Choice, Clone, Copy)]
enum Palette {
    Ember,
    DeepSea,
}

#[derive(Parameters)]
struct Look {
    /// How many rings there are
    #[parameter(default = 9, min = 1, max = 30)]
    rings: u32,
    /// How far the rings are from round
    #[parameter(default = 0.25, min = 0., max = 1.)]
    wobble: f32,
    #[parameter(default = true)]
    filled: bool,
    #[parameter(default = Palette::Ember)]
    palette: Palette,
}

fn main() -> Result<()> {
    let (options, look) = Options::with_parameters::<Look>();
    run_fn_with(options, look, |_gpu, world, look, rng| {
        let offset: f32 = rng.random_range(0.0..100.);
        let (light, dark) = match look.palette {
            Palette::Ember => (LinSrgb::new(1., 0.6, 0.2), LinSrgb::new(0.4, 0.02, 0.01)),
            Palette::DeepSea => (LinSrgb::new(0.5, 0.9, 0.8), LinSrgb::new(0., 0.05, 0.2)),
        };
        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(LinSrgb::new(0.95, 0.9, 0.8));
            canvas.paint(Filled(ctx.world));

            for ring in 0..look.rings {
                let part = ring as f32 / look.rings as f32;
                let radius = 220. * (1. - part);
                let shape: Polygon = (0..120)
                    .map(|i| {
                        let angle = Angle::two_pi() * (i as f32 / 120.);
                        let wave = (angle.radians * 5. + offset + part * 4.).sin();
                        let length = radius * (1. + wave * look.wobble * 0.3);
                        world.center() + V2::from_angle_and_length(angle, length)
                    })
                    .collect();
                canvas.set_color(light.mix(dark, part));
                if look.filled {
                    canvas.paint(Filled(shape));
                } else {
                    canvas.paint(Stroked {
                        element: shape,
                        width: 3.,
                    });
                }
            }
        })
    })
}
