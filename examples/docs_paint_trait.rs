//! Code from `docs/content/posts/painting-the-canvas/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --example docs_paint_trait`.

use accent_paintr::prelude::*;

#[derive(Copy, Clone, Debug)]
struct Flower {
    center: P2,
    radius: f32,
    petals: usize,
}

impl Paint for Flower {
    fn paint(&self, canvas: &mut Canvas) {
        let petal = Angle::two_pi() / self.petals as f32;

        canvas.move_to(self.center);
        for i in 0..self.petals {
            let start = petal * i as f32;
            let left = self.center.translate_along(start, self.radius);
            let right = self.center.translate_along(start + petal, self.radius);
            canvas.cubic_to(left, right, self.center);
        }
        canvas.close_path();
    }
}

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, world, _rng| {
        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(LinSrgb::new(1., 1., 1.));
            canvas.paint(Filled(ctx.world));

            flower(world, canvas);
        })
    })
}

fn flower(world: World, canvas: &mut Canvas) {
    let flower = Flower {
        center: world.center(),
        radius: 250.,
        petals: 7,
    };

    canvas.set_color_alpha(LinSrgb::new(1., 0., 1.), 0.3);
    canvas.paint(Filled(flower));
    canvas.set_color(LinSrgb::new(1., 0., 1.));
    canvas.paint(Stroked {
        width: 2.,
        element: flower,
    });
}
