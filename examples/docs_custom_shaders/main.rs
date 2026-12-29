//! Code from `docs/content/posts/custom-shaders/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! The "Updating Uniforms" code is in `examples/simple.rs`. Run with `cd examples/docs_custom_shaders && cargo run --example docs_custom_shaders`.

use accent_paintr::prelude::*;

#[derive(UniformSet, Copy, Clone, Debug)]
struct Uniforms {
    /// A solid color overlay on the shader pattern.
    color: (f32, f32, f32),
    /// The vector scale of the output.
    scale: f32,
    /// Width of the output.
    width: f32,
    /// Height of the output.
    height: f32,
}

fn main() -> Result<()> {
    run_fn(Options::from_args(), |gpu, world, _rng| {
        let mut program = ShaderProgram::new(&gpu, "pattern.frag")?;
        let uniforms = Uniforms {
            color: LinSrgb::from_color(Hsv::new(0., 0.7, 0.7)).into_components(),
            scale: world.scale,
            width: world.width,
            height: world.height,
        };
        let shader = program.bind(uniforms);

        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(LinSrgb::new(1., 1., 1.));
            canvas.paint(Filled(ctx.world));

            canvas.set_shader(shader.clone());
            let square = Ngon::square(world.center(), 200.);

            canvas.paint(Filled(square));
        })
    })
}
