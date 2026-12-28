//! Code from `docs/content/posts/custom-shaders/default.md`.
//!
//! `tests/docs.rs` fails if the page and this file differ, so change both together.
//!
//! Run with `cd examples/docs_shader_include && cargo run --example docs_shader_include`.

use accent_paintr::prelude::*;

#[derive(UniformSet, Copy, Clone, Debug)]
struct Uniforms {
    scale: f32,
}

fn main() -> Result<()> {
    run_fn(Options::from_args(), |gpu, world, _rng| {
        let mut program =
            ShaderProgram::new_with_include_paths(&gpu, "stripes.frag", &["include"])?;

        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(LinSrgb::new(1., 1., 1.));
            canvas.paint(Filled(ctx.world));

            canvas.set_shader(program.bind(Uniforms { scale: world.scale }));
            canvas.set_color(LinSrgb::new(1., 0., 0.));
            canvas.paint(Filled(Ellipse::circle(world.center(), 200.)));
        })
    })
}
