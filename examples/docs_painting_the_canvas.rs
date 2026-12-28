//! Code from `docs/content/posts/painting-the-canvas/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --example docs_painting_the_canvas`.

use accent_paintr::prelude::*;

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, world, _rng| {
        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(LinSrgb::new(1., 1., 1.));
            canvas.paint(Filled(ctx.world));

            low_level(canvas);
            with_paint(world, canvas);
        })
    })
}

fn low_level(canvas: &mut Canvas) {
    canvas.set_color(LinSrgb::new(1., 0., 1.));
    canvas.move_to(P2::new(430., 225.));
    canvas.line_to(P2::new(83., 225.));
    canvas.line_to(P2::new(256., 525.));
    canvas.close_path();
    canvas.set_stroke_width(10.);
    canvas.stroke();
}

fn with_paint(world: World, canvas: &mut Canvas) {
    canvas.set_color(LinSrgb::new(1., 0., 1.));
    canvas.paint(Stroked {
        width: 2.,
        element: Ngon::triangle(world.center(), /*radius=*/ 200.),
    });
}
