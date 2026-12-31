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

const LAYERS: &str = r##"
style: layers
title: First light over the hills
note: A walk in five parts
"##;

const PRINT: &str = r##"
style: print
title: What the glacier tells us
photo: glacier.jpg
"##;

const NETWORK: &str = r##"
style: network
title: How small towns share their power
"##;

const SERIES: &str = r##"
style: field
preset: bold
title: What the glacier tells us
note: Part 2
color: "#2f7f86"
"##;

/// Returns the fonts of the website with this guide.
fn fonts() -> Result<styles::Fonts> {
    let folder = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../docs/themes/papermood/assets/fonts"
    );
    let font = Font::load(format!("{folder}/instrument-sans/latin.woff2"))?;
    Ok(styles::Fonts {
        title: font.with_weight(700.)?,
        note: font,
    })
}

fn picture(fonts: impl Into<styles::Fonts>, recipe: &str) -> Result<Picture> {
    let load = |name: &str| match name {
        "vegetables.jpg" | "windsurfer.jpg" | "glacier.jpg" => {
            Image::load(format!("{FILES}/photos/{name}"))
        }
        _ => anyhow::bail!("there is no photo with this name"),
    };
    let options = RecipeOptions {
        photos: &load,
        ..RecipeOptions::default()
    };
    styles::all(fonts).paint(recipe, &options)
}

fn main() -> Result<()> {
    let font = Font::load(format!("{FILES}/docs_text/InstrumentSans.ttf"))?;
    let font = styles::Fonts::from(&font);
    for (name, fonts, recipe) in [
        ("rings", &font, RINGS),
        ("field", &font, FIELD),
        ("strokes", &font, STROKES),
        ("blocks", &font, BLOCKS),
        ("layers", &font, LAYERS),
        ("print", &font, PRINT),
        ("network", &font, NETWORK),
        ("series", &fonts()?, SERIES),
    ] {
        let picture = picture(fonts.clone(), recipe)?;
        let file = picture.image_file(&ImageOptions::jpeg())?;
        std::fs::write(format!("{name}.jpg"), file)?;
        println!("{}: {}", name, picture.description().unwrap_or_default());
    }
    Ok(())
}
