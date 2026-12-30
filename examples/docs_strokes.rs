//! Code from `docs/content/posts/images/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --example docs_strokes`.

use accent_paintr::prelude::*;

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, world, rng| {
        let font = Font::from_bytes(include_bytes!("docs_text/InstrumentSans.ttf"))?;
        let photo = Image::load("examples/photos/vegetables.jpg")?.covering(world.rect());
        let title = photo.title(&world, &font, "Market day", &PlaceOptions::new(&world))?;

        let options = StrokeOptions {
            detail: 0.5,
            calm: Some(title.title.bounds()),
            ..StrokeOptions::new(&world)
        };
        let strokes = photo.strokes(&world, &options, rng)?;

        Ok(move |_ctx: Context, canvas: &mut Canvas| {
            canvas.paint(strokes.clone());
            canvas.paint(title.shade.clone());
            canvas.set_color(title.color);
            canvas.paint(Filled(title.title.clone()));
        })
    })
}
