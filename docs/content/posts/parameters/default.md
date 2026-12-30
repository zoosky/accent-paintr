---
title: Parameters
date: 2026-12-29
lead: Change values with sliders while the painting runs.
tags: [docs, parameters]
cover: sliders.png
cover_alt: "A panel with sliders over orange rings."
cover_hidden_in_single: true
menu:
  order: 8
---

Finding the right value often takes many tries. Declare it as a parameter, and you can change it with a slider instead of editing the code.

### Declaring Parameters

Parameters are the fields of a struct:

```rust
#[derive(Choice, Clone, Copy)]
enum Palette {
    Ember,
    DeepSea,
}

#[derive(Parameters)]
struct Look {
    /// How many rings there are
    #[parameter(default = 9, min = 1, max = 30)]
    rings: u32,
    /// How far the rings are from round
    #[parameter(default = 0.25, min = 0., max = 1.)]
    wobble: f32,
    #[parameter(default = true)]
    filled: bool,
    #[parameter(default = Palette::Ember)]
    palette: Palette,
}
```

Each field needs a `default`, and numbers also need `min` and `max`, all of the same type as the field. A field can have one of these types:

- a number, such as `f32` or `u32`, which gets a slider. Click on the number next to it to type a value
- `bool`, which gets a checkbox
- an enum that derives `Choice`, which gets a list
- `String`, which gets a text field. The text is one line with a maximum of 500 characters
- `LinSrgb`, which gets a button for a color. Write the default as `hex(0xff7a3d)`
- `Photo`, which gets a text field for the name of a file. It needs no default. `look.photo.image()` returns the image, or nothing if there is no photo

The comment above a field is shown when the mouse is over its name, and in the help of the command line.

### Using Them

`Options::with_parameters` reads the parameters together with the other options, and `run_fn_with` passes them to your setup function:

```rust
let (options, look) = Options::with_parameters::<Look>();
run_fn_with(options, look, |_gpu, world, look, rng| {
```

There, you use them like any other values:

```rust
let (light, dark) = match look.palette {
    Palette::Ember => (LinSrgb::new(1., 0.6, 0.2), LinSrgb::new(0.4, 0.02, 0.01)),
    Palette::DeepSea => (LinSrgb::new(0.5, 0.9, 0.8), LinSrgb::new(0., 0.05, 0.2)),
};
```

![Rings in orange and red, and a small panel with sliders for them.](sliders.png)

After each change, the painting is set up again with the same seed, and an animation starts from its first frame. **Reset** goes back to the values that the preview started with. **P** hides the panel and shows it again. It is never part of saved pictures.

If a value leads to an error, the terminal shows it, and you can go on with another value.

### On the Command Line

Each parameter is also an option. In names, `-` replaces `_`:

```bash
cargo run --release -- --rings 20 --palette deep-sea --filled false
```

Use this to export a picture with the values that you have found. You do not have to write them down: saved pictures contain them, as described in [Painting a Picture Again](/posts/running-a-painting#painting-a-picture-again).

Write a color as `--color '#ff7a3d'`, and a photo as `--photo storm.jpg`. Saved pictures contain only the name of the photo, not its folder.

### Copying a Recipe

Press **C** in the preview, or click on **Copy as recipe**. This copies the seed, the size and all values as a [recipe](/posts/other-programs#recipes). The terminal also shows the recipe.

The `style` in the recipe is the name of your program. Change it if the other program has a different name for the painting. A recipe always shows frame 1, and it cannot use custom shaders.

With `--watch`, the values that you have changed are kept when the code changes.
