---
title: accent-paintr
description: A brush for generative art. Write a composition in Rust, and accent-paintr paints it in a window or saves it as images.
template: home
menu:
  visible: false
---

Compositions made with [accent-paintr](https://github.com/zoosky/accent-paintr)

- are repeatable, because every random number comes from a seed
- can be exported at any resolution without changing the picture
- use precise, type-safe colors, thanks to [palette](https://docs.rs/palette/0.7/palette/)
- are painted by your graphics card, with a different shader for each path if you like

### What You Need

- A current stable version of [Rust](https://rustup.rs)
- A graphics card with Metal, Vulkan or DirectX 12. All Macs that run a current macOS have Metal. On Linux, the Vulkan driver can be a separate package

On Debian and Ubuntu, also install a compiler, the Vulkan driver and the libraries for the window:

```bash
sudo apt-get install build-essential mesa-vulkan-drivers libvulkan1 \
  libx11-6 libx11-xcb1 libxcursor1 libxi6 libxkbcommon-x11-0
```

### Your First Painting

Create a project and add accent-paintr to it:

```bash
cargo new illustrations && cd illustrations
cargo add --git https://github.com/zoosky/accent-paintr accent-paintr
```

Replace the content of `src/main.rs` with this:

```rust
use accent_paintr::prelude::*;

fn main() -> Result<()> {
    run_fn(Options::from_args(), |_gpu, world, _rng| {
        Ok(move |ctx: Context, canvas: &mut Canvas| {
            canvas.set_color(LinSrgb::new(1., 1., 1.));
            canvas.paint(Filled(ctx.world));

            let max_radius = world.width / 3.;
            let radius = ctx.time.as_secs_f32().cos().abs() * max_radius;

            canvas.set_color(LinSrgb::new(1., 0., 0.));
            canvas.paint(Filled(Ellipse::circle(world.center(), radius)));
        })
    })
}
```

Now run it:

```bash
cargo run --release
```

The first build takes a while. Then a window opens with a red circle that grows and shrinks. Press Escape to close it.

![A red circle that grows and shrinks.](intro-anim.gif)

To save a picture instead, name an output folder:

```bash
cargo run --release -- --frames 24 --output out
```

This saves the first second of the animation as 24 PNG files in the folder `out`.

### The Guide

1. [Being the Illustrator](/posts/being-the-illustrator): the structure of a painting, and randomness
2. [Running a Painting](/posts/running-a-painting): preview, seeds, export and video
3. [Painting the Canvas](/posts/painting-the-canvas): coordinates, colors and your own types
4. [Path Creation](/posts/path-creation): shapes and lines
5. [Path Manipulation](/posts/path-manipulation): move, distort and subdivide
6. [Text](/posts/text): letters as paths
7. [Images](/posts/images): photos and drawings, and their colors
8. [Parameters](/posts/parameters): sliders for the values of a painting
9. [Custom Shaders](/posts/custom-shaders): GLSL for each path
10. [Gallery](/posts/gallery): seven illustrations with their code
