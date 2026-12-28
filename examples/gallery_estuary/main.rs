//! Estuary: layers of warped noise, cut into flat colors like water over sandbanks.
//!
//! Run with `cargo run --release --example gallery_estuary` from the root of the repository.
//! Use `--seed` for another picture.

use accent_paintr::prelude::*;

#[derive(UniformSet, Copy, Clone, Debug)]
struct Uniforms {
    /// Selects the noise.
    seed: u32,
    /// The size of the painting in pixels.
    size: (f32, f32),
}

fn main() -> Result<()> {
    run_fn(Options::from_args(), |gpu, world, _rng| {
        let mut program = ShaderProgram::new(&gpu, "examples/gallery_estuary/estuary.frag")?;
        let uniforms = Uniforms {
            seed: world.seed as u32,
            size: (world.width * world.scale, world.height * world.scale),
        };

        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_shader(program.bind(uniforms));
            canvas.paint(Filled(ctx.world));
        })
    })
}
