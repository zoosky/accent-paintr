//! Vesper: soft fields of color that float on a stained ground, after the paintings of
//! Mark Rothko. The seed chooses the colors and the fields, and `vesper.frag` paints them.
//!
//! Run with `cargo run --release --example gallery_vesper` from the root of the repository.
//! Use `--seed` for another picture.

use accent_paintr::prelude::*;

/// The ground, and the fields from top to bottom.
const PALETTES: [[u32; 4]; 6] = [
    [0xdfc39b, 0xe2541f, 0xf0a63a, 0x2a0f1a],
    [0xc8431d, 0xf4b52e, 0xf0dcae, 0xa3161c],
    [0x1a2140, 0x35579a, 0xc7502c, 0x0f1226],
    [0x7a2331, 0x1f1420, 0xd8402a, 0x8f1c2c],
    [0xd58a3c, 0x23405a, 0xf3dfb0, 0xc23a1e],
    [0x3a2130, 0xd9738a, 0xf0c489, 0x6e1f3c],
];

#[derive(UniformSet, Copy, Clone, Debug)]
struct Uniforms {
    /// Selects the noise.
    seed: u32,
    /// The size of the painting in pixels.
    size: (f32, f32),
    ground: (f32, f32, f32),
    upper: (f32, f32, f32),
    middle: (f32, f32, f32),
    lower: (f32, f32, f32),
    /// The heights of the gaps above and below the middle field, from 0 at the bottom to 1.
    gaps: (f32, f32),
}

fn rgb(hex: u32) -> (f32, f32, f32) {
    let channel = |shift: u32| ((hex >> shift) & 255) as f32 / 255.;
    palette::Srgb::new(channel(16), channel(8), channel(0))
        .into_linear()
        .into_components()
}

fn main() -> Result<()> {
    run_fn(Options::from_args(), |gpu, world, rng| {
        let mut program = ShaderProgram::new(&gpu, "examples/gallery_vesper/vesper.frag")?;
        let [ground, upper, middle, lower] = PALETTES[rng.random_range(0..PALETTES.len())].map(rgb);

        // A narrow band separates the two large fields.
        let above = rng.random_range(0.44..0.62);
        let below = above - rng.random_range(0.1..0.2);
        let uniforms = Uniforms {
            seed: world.seed as u32,
            size: (world.width * world.scale, world.height * world.scale),
            ground,
            upper,
            middle,
            lower,
            gaps: (above, below),
        };

        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_shader(program.bind(uniforms));
            canvas.paint(Filled(ctx.world));
        })
    })
}
