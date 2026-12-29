//! Code from `docs/content/posts/painting-the-canvas/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --example docs_gradients`.

use accent_paintr::prelude::*;

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, world, _rng| {
        Ok(move |_ctx: Context, canvas: &mut Canvas| {
            let (bottom, top) = (P2::new(0., 0.), P2::new(0., world.height));
            let sky = Gradient::linear(bottom, top)
                .color(0., LinSrgb::new(1., 0.45, 0.15))
                .color(0.4, LinSrgb::new(0.6, 0.1, 0.3))
                .color(1., LinSrgb::new(0.02, 0.02, 0.15));
            canvas.set_gradient(&sky);
            canvas.paint(Filled(world));

            let yellow = LinSrgb::new(1., 0.8, 0.3);
            let sun = Gradient::radial(P2::new(256., 260.), 200.)
                .color(0.4, yellow)
                .color_alpha(0.4, yellow, 0.5)
                .color_alpha(1., yellow, 0.);
            canvas.set_gradient(&sun);
            canvas.paint(Filled(Ellipse::circle(P2::new(256., 260.), 200.)));

            canvas.set_color(LinSrgb::new(0.01, 0.01, 0.05));
            canvas.paint(Filled(Rect {
                bottom_left: P2::new(0., 0.),
                width: world.width,
                height: 120.,
            }));
        })
    })
}
