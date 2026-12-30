//! Code from `docs/content/posts/styles/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run --release -p accent-paintr-core --example docs_styles`. It saves the pictures as
//! `rings.jpg` and so on in the current folder.

// Programs outside of this repository rename the crate in their `Cargo.toml` instead.
extern crate accent_paintr_core as accent_paintr;

use accent_paintr::prelude::*;

const FILES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../examples");

const RINGS: &str = r##"
style: rings
title: The quiet hours before a storm
note: By Ágnes Jäger
"##;

const FIELD: &str = r##"
style: field
title: A house at the end of the road
color: "#2f7f86"
"##;

const STROKES: &str = r##"
style: strokes
title: Market day
photo: vegetables.jpg
"##;

const BLOCKS: &str = r##"
style: blocks
title: Why every harbor counts its boats
photo: windsurfer.jpg
"##;

fn picture(font: &Font, recipe: &str) -> Result<Picture> {
    let load = |name: &str| match name {
        "vegetables.jpg" | "windsurfer.jpg" => Image::load(format!("{FILES}/photos/{name}")),
        _ => anyhow::bail!("there is no photo with this name"),
    };
    let options = RecipeOptions {
        photos: &load,
        ..RecipeOptions::default()
    };
    styles::all(font).paint(recipe, &options)
}

fn main() -> Result<()> {
    let font = Font::load(format!("{FILES}/docs_text/InstrumentSans.ttf"))?;
    for (name, recipe) in [
        ("rings", RINGS),
        ("field", FIELD),
        ("strokes", STROKES),
        ("blocks", BLOCKS),
    ] {
        let picture = picture(&font, recipe)?;
        let file = picture.image_file(&ImageOptions::jpeg())?;
        std::fs::write(format!("{name}.jpg"), file)?;
        println!("{}: {}", name, picture.description().unwrap_or_default());
    }
    Ok(())
}
