//! Code from `docs/content/posts/images/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --example docs_photo_titles`.

use accent_paintr::prelude::*;

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, world, _rng| {
        let font = Font::from_bytes(include_bytes!("docs_text/InstrumentSans.ttf"))?;
        let photo = Image::load("docs/content/posts/gallery/gallery-downpour.png")?;
        let photo = photo.covering(world.rect());
        let options = PlaceOptions::new(&world);
        let title = photo.title(&world, &font, "The quiet hours before a storm", &options)?;

        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_image(&photo);
            canvas.paint(Filled(ctx.world));

            canvas.paint(title.shade.clone());
            canvas.set_color(title.color);
            canvas.paint(Filled(title.title.clone()));
        })
    })
}
