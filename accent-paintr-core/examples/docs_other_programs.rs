//! Code from `docs/content/posts/other-programs/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cargo run -p accent-paintr-core --example docs_other_programs`. It saves the picture as
//! `hills.svg` and `hills.jpg` in the current folder.

// Programs outside of this repository rename the crate in their `Cargo.toml` instead.
extern crate accent_paintr_core as accent_paintr;

use accent_paintr::prelude::*;

fn hills(_world: World, rng: &mut ChaCha20Rng) -> Result<impl FnMut(Context, &mut Canvas) + use<>> {
    let noise = Fbm::<Perlin>::new(rng.random());

    Ok(move |ctx: Context, canvas: &mut Canvas| {
        let world = ctx.world;
        canvas.set_color(LinSrgb::new(0.95, 0.75, 0.5));
        canvas.paint(Filled(world));
        canvas.set_color(LinSrgb::new(0.9, 0.3, 0.12));
        let sun = P2::new(world.width * 0.7, world.height * 0.6);
        canvas.paint(Filled(Ellipse::circle(sun, world.height * 0.17)));

        for layer in 0..6 {
            let depth = layer as f32 / 5.;
            let light = 0.45 * (1. - depth) + 0.02;
            canvas.set_color(LinSrgb::new(light, light * 0.7, light * 0.75 + 0.04));
            canvas.move_to(P2::new(0., 0.));
            for step in 0..=100 {
                let x = step as f32 / 100.;
                let height = 0.6 - depth * 0.45 + noise.noise(P2::new(x * 3., layer as f32)) * 0.2;
                canvas.line_to(P2::new(x * world.width, height * world.height));
            }
            canvas.line_to(P2::new(world.width, 0.));
            canvas.fill();
        }
    })
}

fn svg() -> Result<String> {
    let world = World::new(1200., 630., 4);
    let picture = Picture::paint(world, 1, hills)?;
    picture.svg(&SvgOptions {
        title: Some("Hills in the evening".to_string()),
        ..SvgOptions::new("hills")
    })
}

fn jpeg() -> Result<Vec<u8>> {
    let world = World::new(1200., 630., 4);
    let picture = Picture::paint(world, 1, hills)?;
    picture.image_file(&ImageOptions::jpeg())
}

fn main() -> Result<()> {
    std::fs::write("hills.svg", svg()?)?;
    std::fs::write("hills.jpg", jpeg()?)?;
    Ok(())
}
