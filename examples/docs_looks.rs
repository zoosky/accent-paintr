//! Code from `docs/content/posts/images/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --example docs_looks`.

use accent_paintr::prelude::*;

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, world, _rng| {
        let photo = Image::load("docs/content/posts/gallery/gallery-estuary.png")?;
        let looks = [
            Look::gray(1.),
            Look::tint(hex(0xffb46a), 0.8),
            Look::duotone(hex(0x101848), hex(0xffd696), 1.),
            Look::shade(hex(0x101848), 0.7),
        ];
        let photos = looks.map(|look| photo.with_look(look).covering(world.rect()));
        let photo = photo.covering(world.rect());
        let colors = photo.image.colors(5)?;

        Ok(move |ctx: Context, canvas: &mut Canvas| {
            let width = ctx.world.width / 5.;
            for (i, photo) in [&photo].into_iter().chain(&photos).enumerate() {
                canvas.set_image(photo);
                canvas.paint(Filled(Rect {
                    bottom_left: P2::new(i as f32 * width, 0.),
                    width,
                    height: ctx.world.height,
                }));
            }

            for (i, color) in colors.iter().enumerate() {
                let center = P2::new((i as f32 + 0.5) * width, width / 2.);
                canvas.set_color(hex(0xffffff));
                canvas.paint(Filled(Ellipse::circle(center, width * 0.3)));
                canvas.set_color(*color);
                canvas.paint(Filled(Ellipse::circle(center, width * 0.27)));
            }
        })
    })
}
