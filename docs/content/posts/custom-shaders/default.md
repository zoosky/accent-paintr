---
title: Custom Shaders
date: 2026-12-28
lead: Shade each path with its own shader.
tags: [docs, shaders]
cover: custom-shaders-include.png
cover_alt: "A circle with red and black stripes."
cover_hidden_in_single: true
menu:
  order: 9
---

A fragment shader is a small program that runs on the graphics card and computes the color of each pixel. With accent-paintr, you can shade each path with a different one, and pass your own values to it.

### Writing a Shader

We start with this simple GLSL fragment shader, which fades from white on the left to a color on the right. Save it as `pattern.frag` in the root of your project, next to `Cargo.toml`:

```c
#version 400

uniform vec3 color;
uniform float scale;
uniform float height;
uniform float width;

in vec2 v_position;

out vec4 frag;

void main() {
  vec2 pos = v_position / scale;

  vec3 white = vec3(1., 1., 1.);

  frag = vec4(mix(white, color, pos.x / width), 1.);
}
```

accent-paintr passes two inputs to your shader. Declare the ones you need:

- `in vec2 v_position` is the position in the painting in output pixels, counted from the bottom left. Prefer it to `gl_FragCoord`, which differs between the preview window and saved files
- `in vec4 v_color` is the color that you set on the canvas

Divide `v_position` by the scale to get the coordinates you use in Rust. Without this, the pattern changes when you export with a different `--scale`.

The output is linear color, like `LinSrgb`.

### Passing Values

The values that you pass to a shader are called uniforms. Define a struct for them, with a field for each `uniform` in the GLSL:

```rust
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
```

`UniformSet` passes each field to the uniform with the same name. These field types work:

- `f32`, `f64`, `i32`, `u32`, `i64`, `u64` and `bool`
- tuples and arrays of two to four of them, for the vector types of GLSL. For example, `(f32, f32)` and `[f32; 2]` are a `vec2`
- square arrays of `f32` or `f64`, such as `[[f32; 3]; 3]`, for matrices

Shaders calculate with 32 bits, so `f64` becomes a `float` and `u64` a `uint`. A whole number that is too large gives an error. Textures, lists such as `uniform float a[3]` and start values such as `uniform float a = 1.` do not work.

### Using the Shader

Load the shader in the setup, bind the uniforms to it, and set the result on the canvas:

```rust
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
```

![A square that fades from white to red.](custom-shaders-shader.gif)

The path of the shader is relative to the folder you run the painting from.

A shader applies to everything you paint after `set_shader`, until the end of the frame. Paint anything that needs plain colors before it. Each change of shader takes time: ten in a frame are fine, hundreds are slow.

### Updating Uniforms

To animate a shader, bind new values in every frame. Declare the uniforms with `let mut uniforms`, remove the line `let shader = program.bind(uniforms);`, and replace `canvas.set_shader(shader.clone());` in the paint function with this:

```rust
let hue = ctx.time.as_secs_f32().sin().abs() * 40.;
uniforms.color = LinSrgb::from_color(Hsv::new(hue, 0.7, 0.7)).into_components();
canvas.set_shader(program.bind(uniforms));
```

![The square changes from red to orange and back.](custom-shaders-anim.gif)

### Editing While It Runs

`bind` also checks whether the shader file has changed. If you call it in every frame, as above, you can edit the GLSL while the painting runs, and the window shows the result as soon as you save.

If the new code has an error, `bind` prints it in the terminal and the painting continues with the last shader that worked. Use `try_bind` to handle the error yourself.

### Sharing Code Between Shaders

Shaders can include other files. Save this function as `include/wave.frag`:

```c
float wave(float x, float wavelength) {
  return 0.5 + 0.5 * cos(6.2831853 * x / wavelength);
}
```

And this shader as `stripes.frag`:

```c
#version 400

#include "wave.frag"

uniform float scale;

in vec2 v_position;
in vec4 v_color;

out vec4 frag;

void main() {
  vec2 pos = v_position / scale;

  frag = vec4(v_color.rgb * wave(pos.x, 64.), v_color.a);
}
```

Load it with `new_with_include_paths`, and list the folders to search for included files:

```rust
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
```

![A red circle with dark vertical stripes.](custom-shaders-include.png)

This shader uses `v_color`, so the canvas color still applies. Changes in included files are picked up while the painting runs, too.
