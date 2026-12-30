---
title: Other Programs
date: 2026-12-30
lead: Paint in your own program, without a window or a graphics card.
tags: [docs, core]
cover: hills.jpg
cover_alt: "Layers of hills in front of a low sun."
cover_hidden_in_single: true
menu:
  order: 10
---

The crate `accent-paintr-core` has the canvas, the shapes, text, images and everything else that describes a picture. It has no window, no command line and no shaders. So it works on a server, or as a plugin in WebAssembly (`wasm32-wasip1`).

Add it with the name of the desktop tool:

```bash
cargo add --git https://github.com/zoosky/accent-paintr --rename accent-paintr accent-paintr-core
```

Then the same code works with both crates, also `use accent_paintr::prelude::*;`. A good way to work is to design a painting in the preview, and to use its function in the other program:

```rust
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
```

In the desktop tool, this function belongs to `run_fn(Options::from_args(), |_gpu, world, rng| hills(world, rng))`.

### SVG for a Web Page

`Picture::paint` paints a frame. Files from the desktop tool show frame 1 if you set nothing else, so use this one to get the same picture. `svg` returns a text that you can place inside of a page:

```rust
fn svg() -> Result<String> {
    let world = World::new(1200., 630., 4);
    let picture = Picture::paint(world, 1, hills)?;
    picture.svg(&SvgOptions {
        title: Some("Hills in the evening".to_string()),
        ..SvgOptions::new("hills")
    })
}
```

`SvgOptions::new` gets a prefix for the ids in the picture. Use another one for each picture in a page, or else they use the gradients of each other. You can also set:

- `width`, the width on the screen in pixels
- `limit`, the most bytes that the picture can have. It is 200 kB if you do not change it
- `title` and `description`, which screen readers say

A photo makes an SVG large. `Image::with_link` sets an address, and the page loads the photo from there. `Image::linked` works without reading the photo at all.

### JPEG and PNG Files

`image_file` returns the content of a file:

```rust
fn jpeg() -> Result<Vec<u8>> {
    let world = World::new(1200., 630., 4);
    let picture = Picture::paint(world, 1, hills)?;
    picture.image_file(&ImageOptions::jpeg())
}
```

`ImageOptions::png()` keeps each pixel, and is transparent where nothing is painted. JPEG files are white there. The scale of the world multiplies the number of pixels. The seed and the size of the world are stored in the file, and `texts` adds more.

![Layers of hills in front of a low sun.](hills.jpg)

### Recipes

A recipe is a short text that names a painting and its values. Use it when the person who wants a picture does not write code, for example the author of an article:

```yaml
style: tide
title: What the tide brings
color: "#ff7a3d"
waves: 40
```

The values are the [parameters](/posts/parameters) of the painting:

```rust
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
```

Give your program a list of paintings. `add` gets a name and the setup function. The function `paint` reads the recipe:

```rust
fn svg(recipe: &str) -> Result<String> {
    let paintings = Paintings::new().add("tide", tide);
    let picture = paintings.paint(recipe, &RecipeOptions::default())?;
    picture.svg(&SvgOptions::new("tide"))
}
```

![Orange waves below the title "What the tide brings".](tide.svg)

Each line has a name, a colon, a space and a value. This is a small part of YAML:

- `style` is necessary. It is the name of the painting
- `seed`, `width` and `height` are possible in each recipe
- `#` starts a comment. Thus a color needs quotes, and also a text that contains a colon and a space

A mistake gives a `RecipeError` with the line and with the values that are possible.

A recipe without a `seed` gets one from its `title`. Thus each title has a different picture. If the author changes the title, the whole picture changes. To keep a picture, write its seed into the recipe. `picture.world().seed` contains it.

`RecipeOptions` contains the decisions of your program:

- `size` and `scale` set the size of a picture if the recipe does not set it
- `photos` is a function that gets the name of a photo and returns the image. Without this function, a photo in a recipe is an error. Check the name and the size of the file before you load it, because recipes can come from other people
- `limits` sets the maximum number of pixels, paths and points. If a painting needs more, you get an error and no picture. The function `stop` can end a painting that needs too much time

### Differences to the Desktop Tool

- Shaders are missing. A path with a custom shader gets its plain color, and `picture.has_shader()` tells you
- Half transparent colors are mixed as browsers do it, in sRGB. The desktop tool mixes them as light, so they are a little lighter or darker there. The same is true for the blend modes. Press **W** in the preview to see the colors of the web
- Smooth edges can differ by a shade
- JPEG and PNG files are painted with 8 bits per color. Paint with an opacity below about 0.002 changes nothing, and tones from thousands of very faint layers become too weak. The desktop tool keeps them

Photos take the most time. Paint all shapes with the same photo one after the other, because then the photo is painted only once. With other shapes in between, or if the photo has transparent pixels, each shape needs as long as a whole photo.

The same seed gives the same picture on each system. If your painting calculates with functions such as `sin`, their last digit can depend on the system, but not in WebAssembly.
