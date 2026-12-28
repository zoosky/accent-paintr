//! Code from `docs/content/posts/path-creation/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --example docs_path_creation`.

use accent_paintr::prelude::*;

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, world, _rng| {
        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(LinSrgb::new(1., 1., 1.));
            canvas.paint(Filled(ctx.world));

            canvas.set_color(LinSrgb::new(1., 0., 1.));
            immediate(canvas);
            held(world, canvas);
        })
    })
}

fn immediate(canvas: &mut Canvas) {
    canvas.move_to(P2::new(430., 225.));
    canvas.line_to(P2::new(83., 225.));
    canvas.line_to(P2::new(256., 525.));
    canvas.close_path();
    canvas.set_stroke_width(2.);
    canvas.stroke();
}

fn held(world: World, canvas: &mut Canvas) {
    let triangle = Ngon::triangle(world.center(), 200.);
    let repeated = std::iter::successors(Some(triangle), |t| Some(t.clone().scale(0.9)));

    for triangle in repeated.take(15) {
        canvas.paint(Stroked {
            width: 2.,
            element: triangle,
        });
    }
}
