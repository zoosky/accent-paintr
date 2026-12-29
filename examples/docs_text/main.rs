//! Code from `docs/content/posts/text/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --example docs_text`.

use accent_paintr::prelude::*;

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, world, _rng| {
        let font = Font::from_bytes(include_bytes!("InstrumentSans.ttf"))?;
        let title = font.text("Voyage", 130.)?.at(world.center(), Align::Center);
        let wave = font.text("one letter at a time", 40.)?;
        let wave = wave.at(P2::new(world.width / 2., 200.), Align::Center);

        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(LinSrgb::new(1., 1., 1.));
            canvas.paint(Filled(ctx.world));

            canvas.set_color(LinSrgb::new(0., 0., 0.));
            canvas.paint(Stroked {
                width: 5.,
                element: title.clone(),
            });
            canvas.set_color(LinSrgb::new(1., 0., 1.));
            canvas.paint(Filled(title.clone()));

            canvas.set_color(LinSrgb::new(0., 0., 0.));
            for letter in wave.letters() {
                let turn = Angle::radians((letter.center().x / 40.).sin() * 0.4);
                canvas.paint(Filled(letter.clone().rotate(letter.center(), turn)));
            }
        })
    })
}
