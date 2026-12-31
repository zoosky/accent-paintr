//! The style `network` in the desktop tool, see `docs/content/posts/styles/default.md`.
//!
//! Run with `cargo run --release --example style_network -- --width 1200 --height 630`.

use accent_paintr::prelude::*;

fn main() -> Result<()> {
    let (options, look) = Options::with_parameters::<styles::Network>();
    run_fn_with(options, look, |_gpu, world, look, rng| {
        let font = Font::from_bytes(include_bytes!("docs_text/InstrumentSans.ttf"))?;
        styles::network(&styles::Fonts::from(&font), world, look, rng)
    })
}
