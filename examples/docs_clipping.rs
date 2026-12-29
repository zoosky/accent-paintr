//! Code from `docs/content/posts/painting-the-canvas/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --example docs_clipping`.

use accent_paintr::prelude::*;

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, _world, _rng| {
        Ok(|ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(LinSrgb::new(1., 1., 1.));
            canvas.paint(Filled(ctx.world));

            canvas.set_color(LinSrgb::new(0.02, 0.05, 0.2));
            let moon = Ellipse::circle(P2::new(256., 460.), 150.);
            canvas.clip(moon, |canvas| {
                for i in 0..16 {
                    canvas.paint(Filled(Rect {
                        bottom_left: P2::new(0., 310. + i as f32 * 20.),
                        width: 512.,
                        height: 2. + i as f32,
                    }));
                }
            });

            canvas.set_blend_mode(BlendMode::Multiply);
            for (x, y, color) in [
                (206., 190., LinSrgb::new(0., 0.6, 0.9)),
                (306., 190., LinSrgb::new(0.9, 0.05, 0.4)),
                (256., 110., LinSrgb::new(1., 0.8, 0.)),
            ] {
                canvas.set_color(color);
                canvas.paint(Filled(Ellipse::circle(P2::new(x, y), 90.)));
            }
            canvas.set_blend_mode(BlendMode::Normal);
        })
    })
}
