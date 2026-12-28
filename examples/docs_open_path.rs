//! Code from `docs/content/posts/path-creation/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --example docs_open_path`.

use accent_paintr::prelude::*;

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, world, _rng| {
        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(LinSrgb::new(1., 1., 1.));
            canvas.paint(Filled(ctx.world));

            canvas.set_color(LinSrgb::new(1., 0., 1.));
            wave(world, canvas);
        })
    })
}

fn wave(world: World, canvas: &mut Canvas) {
    let points = (0..=100).map(|i| {
        let x = i as f32 / 100.;
        let y = (x * 4. * PI).sin() * 100.;
        P2::new(x * world.width, world.center().y + y)
    });

    canvas.paint(Stroked {
        width: 4.,
        element: FlatIterPath::new(points, /*closed=*/ false),
    });
}
