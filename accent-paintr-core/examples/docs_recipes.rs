//! Code from `docs/content/posts/other-programs/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run -p accent-paintr-core --example docs_recipes`. It saves the picture as
//! `tide.svg` in the current folder.

// Programs outside of this repository rename the crate in their `Cargo.toml` instead.
extern crate accent_paintr_core as accent_paintr;

use accent_paintr::prelude::*;

#[derive(Parameters)]
struct Tide {
    #[parameter(default = "Untitled")]
    title: String,
    #[parameter(default = hex(0x4e8098))]
    color: LinSrgb,
    #[parameter(default = 24, min = 1, max = 80)]
    waves: u32,
    /// Shown behind the waves
    photo: Photo,
}

fn tide(
    world: World,
    look: Tide,
    rng: &mut ChaCha20Rng,
) -> Result<impl FnMut(Context, &mut Canvas) + use<>> {
    let font = include_bytes!("../../examples/docs_text/InstrumentSans.ttf");
    let title = Font::from_bytes(&font[..])?.text(&look.title, world.height / 9.)?;
    let noise = Fbm::<Perlin>::new(rng.random());

    Ok(move |_: Context, canvas: &mut Canvas| {
        canvas.set_color(hex(0x0b1020));
        canvas.paint(Filled(world));
        if let Some(image) = look.photo.image() {
            canvas.set_image(&image.covering(world.rect()));
            canvas.paint(Filled(world));
        }
        canvas.set_color(look.color);
        for wave in 0..look.waves {
            let part = wave as f32 / look.waves as f32;
            for step in 0..=60 {
                let x = step as f32 / 60.;
                let y = part * 0.5 + noise.noise(P2::new(x * 3., part * 2.)) * 0.15;
                let point = P2::new(x * world.width, y * world.height);
                match step {
                    0 => canvas.move_to(point),
                    _ => canvas.line_to(point),
                }
            }
            canvas.stroke();
        }
        canvas.set_color(hex(0xf4efe6));
        let place = P2::new(world.width / 16., world.height * 0.8);
        canvas.paint(Filled(title.clone().at(place, Align::Left)));
    })
}

const RECIPE: &str = r##"
style: tide
title: What the tide brings
color: "#ff7a3d"
waves: 40
"##;

fn svg(recipe: &str) -> Result<String> {
    let paintings = Paintings::new().add("tide", tide);
    let picture = paintings.paint(recipe, &RecipeOptions::default())?;
    picture.svg(&SvgOptions::new("tide"))
}

fn main() -> Result<()> {
    std::fs::write("tide.svg", svg(RECIPE)?)?;
    Ok(())
}
