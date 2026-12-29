//! Code from `docs/content/posts/01.being-the-illustrator/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --example docs_randomness`.

use accent_paintr::prelude::*;

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, world, rng| {
        let dots: Vec<Ellipse> = (0..300)
            .map(|_| {
                let x = rng.random_range(0.0..world.width);
                let y = rng.random_range(0.0..world.height);
                Ellipse::circle(P2::new(x, y), rng.random_range(2.0..12.))
            })
            .collect();

        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(LinSrgb::new(1., 1., 1.));
            canvas.paint(Filled(ctx.world));

            canvas.set_color(LinSrgb::new(1., 0., 0.));
            for dot in &dots {
                canvas.paint(Filled(*dot));
            }
        })
    })
}
