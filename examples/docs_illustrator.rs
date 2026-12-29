//! Code from `docs/content/posts/01.being-the-illustrator/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --example docs_illustrator`.

use accent_paintr::prelude::*;

struct MyIllustrator {
    world: World,
}

impl Illustrator for MyIllustrator {
    fn setup(_gpu: Gpu, world: World, _rng: &mut ChaCha20Rng) -> Result<Self> {
        Ok(Self { world })
    }

    fn paint(&mut self, ctx: Context, canvas: &mut Canvas) {
        canvas.set_color(LinSrgb::new(1., 1., 1.));
        canvas.paint(Filled(ctx.world));

        canvas.set_color(LinSrgb::new(1., 0., 0.));
        canvas.paint(Filled(Ellipse::circle(self.world.center(), 100.)));
    }
}

fn main() -> Result<()> {
    run::<MyIllustrator>(Options::from_args())
}

/// The outline of a function-based painting. Only compiled, because it paints nothing.
#[allow(dead_code, unused_variables)]
fn outline() -> Result<()> {
    run_fn(Options::from_args(), |gpu, world, rng| {
        Ok(move |ctx: Context, canvas: &mut Canvas| {
            // Paint frames here
        })
    })
}
