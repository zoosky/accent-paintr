//! Code from `docs/content/posts/path-manipulation/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --example docs_transforms`.

use accent_paintr::prelude::*;

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, world, _rng| {
        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(LinSrgb::new(1., 1., 1.));
            canvas.paint(Filled(ctx.world));

            canvas.set_color(LinSrgb::new(1., 0., 0.));
            wreath(world, canvas);
        })
    })
}

fn wreath(world: World, canvas: &mut Canvas) {
    let triangle = Polygon::from(Ngon::triangle(world.center(), 60.));
    let top = triangle.translate(V2::new(0., 150.));

    for i in 0..12 {
        let size = 1. - i as f32 * 0.07;
        let turn = Angle::degrees(i as f32 * 30.);
        canvas.paint(Stroked {
            width: 2.,
            element: top.clone().scale(size).rotate(world.center(), turn),
        });
    }
}
