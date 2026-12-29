//! Code from `docs/content/posts/images/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --example docs_image`.

use accent_paintr::prelude::*;

fn main() -> Result<()> {
    run_fn(Options::from_args(), |gpu, world, _rng| {
        let file = "docs/content/posts/gallery/gallery-boulevard.png";
        let photo = Image::load(&gpu, file)?.covering(world.rect());

        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(LinSrgb::new(1., 1., 1.));
            canvas.paint(Filled(ctx.world));

            for x in (8..512).step_by(16) {
                for y in (8..650).step_by(16) {
                    let center = P2::new(x as f32, y as f32);
                    if let Some(color) = photo.color_at(center) {
                        canvas.set_color(color.color);
                        canvas.paint(Filled(Ellipse::circle(center, 7.)));
                    }
                }
            }

            canvas.set_image(&photo);
            canvas.paint(Filled(Ellipse::circle(ctx.world.center(), 180.)));
        })
    })
}
