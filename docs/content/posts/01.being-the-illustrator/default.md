---
title: Being the Illustrator
date: 2026-12-28
lead: The interface between your code and accent-paintr.
tags: [docs, illustrator]
cover: randomness.png
cover_alt: "Red dots of different sizes, scattered at random."
cover_hidden_in_single: true
menu:
  order: 1
---

A painting has two parts. The setup runs once for each seed and prepares what the whole composition needs. The paint step then runs for every frame and draws it.

### The Illustrator Trait

To paint, implement the trait [Illustrator](https://github.com/zoosky/accent-paintr/blob/main/src/lib.rs):

```rust
/// A trait for types which paint canvases.
pub trait Illustrator: Sized {
    /// Constructs the illustrator.
    ///
    /// This would be a place to compile any GLSL or construct any expensive
    /// resources needed across the whole composition.
    fn setup(gpu: Gpu, world: World, rng: &mut ChaCha20Rng) -> Result<Self>;

    /// Paints a single frame.
    fn paint(&mut self, ctx: Context, canvas: &mut Canvas);
}
```

Then run it from `main`:

```rust
run::<MyIllustrator>(Options::from_args())
```

`Options::from_args()` reads the command line, so you can change the size, resolution, seed and output of a painting without changing its code. [Running a Painting](/posts/running-a-painting) explains the options.

### Painting with a Function

For most paintings a function is enough. `run_fn` takes a setup function, which returns the function that paints each frame. The painting on the [home page](/) works this way:

```rust
run_fn(Options::from_args(), |gpu, world, rng| {
    Ok(move |ctx: Context, canvas: &mut Canvas| {
        // Paint frames here
    })
})
```

The setup function receives:

- `gpu`, a handle to the graphics card, which you need to [load shaders](/posts/custom-shaders)
- `world`, with the `width`, `height`, `scale` and `seed` of the painting
- `rng`, a random number generator that starts from the seed

The paint function receives a [Canvas](https://github.com/zoosky/accent-paintr/blob/main/accent-paintr-core/src/canvas.rs) to [paint on](/posts/painting-the-canvas), and a [Context](https://github.com/zoosky/accent-paintr/blob/main/accent-paintr-core/src/world.rs) with:

- `ctx.world`, the same world as in the setup
- `ctx.frame`, the number of the frame, starting at 0
- `ctx.time`, the time in the painting. It is the frame number divided by the frame rate, so an animation is the same however long each frame takes to paint
- `ctx.rng`, the random number generator from the setup

Each frame starts with an empty canvas, so paint the background every time. To paint on top of the frame before instead, see [Building Up a Picture](/posts/running-a-painting#building-up-a-picture).

### Using Randomness

Take every random number from `rng` or `ctx.rng`. The same seed then always gives the same painting, and a new seed gives a new one.

Where you take the numbers matters. In the setup, you compose the picture once and every frame shows the same composition:

```rust
let dots: Vec<Ellipse> = (0..300)
    .map(|_| {
        let x = rng.random_range(0.0..world.width);
        let y = rng.random_range(0.0..world.height);
        Ellipse::circle(P2::new(x, y), rng.random_range(2.0..12.))
    })
    .collect();

Ok(move |ctx: Context, canvas: &mut Canvas| {
    canvas.set_color(LinSrgb::new(1., 1., 1.));
    canvas.paint(Filled(ctx.world));

    canvas.set_color(LinSrgb::new(1., 0., 0.));
    for dot in &dots {
        canvas.paint(Filled(*dot));
    }
})
```

![Red dots of different sizes, scattered at random.](randomness.png)

If you take them from `ctx.rng` in the paint function instead, each frame gets new numbers and the dots jump around.
