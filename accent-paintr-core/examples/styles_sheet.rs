//! Paints a sheet with all styles, titles and photos, so that a person can look at them before a
//! release. Taste cannot be tested.
//!
//! Run with `cargo run --release -p accent-paintr-core --example styles_sheet -- <folder>`, and open
//! `index.html` in the folder.

extern crate accent_paintr_core as accent_paintr;

use accent_paintr::prelude::*;
use std::{fmt::Write, path::Path};

const TITLES: [&str; 5] = [
    "Wind",
    "The quiet hours before a storm",
    "A house at the end of the road",
    "Why every harbor counts its boats after the first long night of winter",
    "What we learned when we moved our whole workshop to a small town by the sea and stayed for a year",
];
const PHOTOS: [&str; 6] = ["", "windsurfer", "vegetables", "fog", "night", "glacier"];
const SETS: [&str; 4] = ["paper", "night", "color", "soft"];
const SIZES: [(u32, u32); 3] = [(1200, 630), (1600, 900), (1000, 1000)];
const STYLES: [&str; 7] = [
    "rings", "field", "strokes", "blocks", "layers", "print", "network",
];

fn main() -> Result<()> {
    let folder = std::env::args().nth(1);
    let folder = folder.ok_or_else(|| anyhow::anyhow!("the first argument is a folder"))?;
    let folder = Path::new(&folder);
    std::fs::create_dir_all(folder)?;

    // The name of each file, and its recipe.
    let mut pictures = vec![];
    let mut page = String::from(
        "<!doctype html><meta charset=\"utf-8\"><title>Styles</title><style>body{font:16px \
         sans-serif;margin:2rem}div{display:grid;grid-template-columns:repeat(6,1fr);gap:8px}\
         img{width:100%}</style>",
    );
    for style in STYLES {
        let mut group = vec![];
        for (row, title) in TITLES.iter().enumerate() {
            for (column, photo) in PHOTOS.iter().enumerate() {
                let note = if row % 2 == 1 { "By Ágnes Jäger" } else { "" };
                group.push((
                    format!("{}-{}-{}", style, row, column),
                    format!("title: {}\nnote: {}\nphoto: {}", title, note, photo),
                ));
            }
        }
        for (i, (width, height)) in SIZES.into_iter().enumerate() {
            for photo in ["", "windsurfer"] {
                let size = format!("width: {}\nheight: {}", width, height);
                group.push((
                    format!("{}-size-{}{}", style, i, photo),
                    format!("title: {}\nphoto: {}\n{}", TITLES[1], photo, size),
                ));
            }
        }
        for set in SETS {
            for photo in ["", "glacier", "vegetables"] {
                let colors = format!("colors: {}\ncolor: \"#2f7f86\"", set);
                group.push((
                    format!("{}-{}{}", style, set, photo),
                    format!("title: {}\nphoto: {}\n{}", TITLES[2], photo, colors),
                ));
            }
        }
        let _ = write!(page, "<h1>{}</h1><div>", style);
        for (name, lines) in group {
            let _ = write!(page, "<img src=\"{}.jpg\" alt=\"\">", name);
            pictures.push((name, format!("style: {}\n{}", style, lines)));
        }
        page += "</div>";
    }
    std::fs::write(folder.join("index.html"), page)?;

    pictures.par_iter().try_for_each(|(name, recipe)| {
        let font =
            Font::from_bytes(&include_bytes!("../../examples/docs_text/InstrumentSans.ttf")[..])?;
        let photos = |name: &str| Image::load(format!("examples/photos/{}.jpg", name));
        let options = RecipeOptions {
            photos: &photos,
            ..RecipeOptions::default()
        };
        let picture = styles::all(&font).paint(recipe, &options);
        let picture = picture.map_err(|e| anyhow::anyhow!("{}: {}\n{}", name, e, recipe))?;
        let file = picture.image_file(&ImageOptions::jpeg())?;
        std::fs::write(folder.join(format!("{}.jpg", name)), file)?;
        Ok(())
    })
}
