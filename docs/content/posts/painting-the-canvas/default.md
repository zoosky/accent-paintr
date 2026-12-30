---
title: Painting the Canvas
date: 2026-12-28
lead: Coordinates, colors, and the canvas you paint on.
tags: [docs, canvas]
cover: gradients.png
cover_alt: "A sunset made of gradients."
cover_hidden_in_single: true
menu:
  order: 3
---

You paint on a [Canvas](https://github.com/zoosky/accent-paintr/blob/main/accent-paintr-core/src/canvas.rs). It has drawing operations for building a path, and for filling or stroking it. For example, this strokes a triangle:

```rust
canvas.set_color(LinSrgb::new(1., 0., 1.));
canvas.move_to(P2::new(430., 225.));
canvas.line_to(P2::new(83., 225.));
canvas.line_to(P2::new(256., 525.));
canvas.close_path();
canvas.set_stroke_width(10.);
canvas.stroke();
```

![A stroked triangle.](basics-triangle.gif)

### Coordinates

The origin is the bottom left corner. `x` grows to the right and `y` grows upwards, to `world.width` and `world.height`. Angles start on the right and grow counterclockwise.

`P2` is a point and `V2` is a vector. `world.center()` returns the middle of the painting. Place things relative to the world instead of using fixed numbers, and the painting also works in other sizes.

### Paths

`move_to` starts a path. These operations add to it:

- `line_to` adds a straight line
- `quadratic_to` and `cubic_to` add Bézier curves with one or two control points
- `arc` adds a part of an ellipse
- `close_path` joins the end to the start

`fill` paints the area inside the path, and `stroke` paints a line along it. Both use up the path, so build it again if you want to do both. The canvas holds one path at a time: `move_to` discards a path that you have not painted yet.

### Lines

`set_stroke_width` sets the width of lines, `set_line_ends` the look of their ends and `set_line_corners` that of their corners. They apply to every `stroke` after them, also to shapes in `Stroked`:

```rust
canvas.set_stroke_width(40.);
canvas.set_line_ends(ends);
canvas.set_line_corners(corners);
canvas.move_to(P2::new(80., y));
canvas.line_to(P2::new(200., y + 100.));
canvas.line_to(P2::new(300., y));
canvas.line_to(P2::new(430., y));
canvas.stroke();
```

![Three thick lines with different ends and corners.](lines.png)

From top to bottom, the lines have these settings:

- `LineEnds::Flat` and `LineCorners::Pointed`, which you get if you set nothing
- `LineEnds::Round` and `LineCorners::Round`
- `LineEnds::Square` and `LineCorners::Cut`

If a transparent line crosses itself, it is darker there, because each part of it is painted.

`Square` ends are longer than `Flat` ones by half the width of the line. To paint a dot, use `Round` ends and a `line_to` the point where the line starts.

### Colors

`set_color` applies to everything you paint after it. It accepts the color types of [palette](https://docs.rs/palette/0.7/palette/), such as `LinSrgb` and `Hsv`. `set_color_alpha` also takes an opacity between 0 and 1.

`LinSrgb` holds linear light, which is what accent-paintr calculates with. Color pickers and hex codes use sRGB instead. If you pass their numbers to `LinSrgb` unchanged, the colors come out too light, so convert them with `palette::Srgb::new(0.8, 0.4, 0.2).into_linear()`. Saved files are always in sRGB.

### Gradients

A gradient paints with several colors instead of one. A linear gradient goes from one point to another:

```rust
let (bottom, top) = (P2::new(0., 0.), P2::new(0., world.height));
let sky = Gradient::linear(bottom, top)
    .color(0., LinSrgb::new(1., 0.45, 0.15))
    .color(0.4, LinSrgb::new(0.6, 0.1, 0.3))
    .color(1., LinSrgb::new(0.02, 0.02, 0.15));
canvas.set_gradient(&sky);
canvas.paint(Filled(world));
```

Each color has a place, from 0 at the first point to 1 at the second. The colors between them are mixed in linear light.

A radial gradient goes from a center to a circle around it. Here the sun ends with a sharp edge, because two colors have the same place, and its glow fades out:

```rust
let yellow = LinSrgb::new(1., 0.8, 0.3);
let sun = Gradient::radial(P2::new(256., 260.), 200.)
    .color(0.4, yellow)
    .color_alpha(0.4, yellow, 0.5)
    .color_alpha(1., yellow, 0.);
canvas.set_gradient(&sun);
canvas.paint(Filled(Ellipse::circle(P2::new(256., 260.), 200.)));
```

![A sun with a glow in front of an evening sky.](gradients.png)

The points belong to the painting and not to the path, so several shapes can share one gradient. It also works for lines. The next `set_color` or `set_shader` ends it. A gradient has up to 16 colors.

### Clipping

`clip` limits everything that a function paints to a shape. This paints stripes, but only inside of a circle:

```rust
let moon = Ellipse::circle(P2::new(256., 460.), 150.);
canvas.clip(moon, |canvas| {
    for i in 0..16 {
        canvas.paint(Filled(Rect {
            bottom_left: P2::new(0., 310. + i as f32 * 20.),
            width: 512.,
            height: 2. + i as f32,
        }));
    }
});
```

The shape can also be text, or lines with `Stroked`. Its own color does not matter. A `clip` inside of another one shows only what is in both shapes.

### Blend Modes

A blend mode sets how new paint is mixed with the paint below:

- `Normal` covers it
- `Multiply` makes it darker, like colored glass or printed ink
- `Screen` makes it lighter, like the light of two projectors
- `Add` adds the light of both colors, so bright places become white quickly

It is used until you set another one:

```rust
canvas.set_blend_mode(BlendMode::Multiply);
for (x, y, color) in [
    (206., 190., LinSrgb::new(0., 0.6, 0.9)),
    (306., 190., LinSrgb::new(0.9, 0.05, 0.4)),
    (256., 110., LinSrgb::new(1., 0.8, 0.)),
] {
    canvas.set_color(color);
    canvas.paint(Filled(Ellipse::circle(P2::new(x, y), 90.)));
}
canvas.set_blend_mode(BlendMode::Normal);
```

![Blue stripes in the shape of a circle. Below, circles in cyan, magenta and yellow lie on top of each other and mix to blue, green, red and almost black.](clipping.png)

Colors are mixed as light. Programs for SVG files mix their sRGB values, so mixed colors can look a bit different there. Press **W** in the preview to see that. Not all programs know `Add` in SVG files.

### The Paint Trait

You rarely have to work at this low level. Any type that implements [Paint](https://github.com/zoosky/accent-paintr/blob/main/accent-paintr-core/src/paint.rs) knows how to draw its own path, and the shapes in accent-paintr do. Wrap a shape in `Filled` or `Stroked` to paint it. This strokes an equilateral triangle:

```rust
canvas.set_color(LinSrgb::new(1., 0., 1.));
canvas.paint(Stroked {
    width: 2.,
    element: Ngon::triangle(world.center(), /*radius=*/ 200.),
});
```

[Path Creation](/posts/path-creation) lists the shapes.

### Painting Your Own Types

Implement `Paint` for your own patterns, and you can use them like the built-in shapes. This flower draws one path, with a curve for each petal:

```rust
#[derive(Copy, Clone, Debug)]
struct Flower {
    center: P2,
    radius: f32,
    petals: usize,
}

impl Paint for Flower {
    fn paint(&self, canvas: &mut Canvas) {
        let petal = Angle::two_pi() / self.petals as f32;

        canvas.move_to(self.center);
        for i in 0..self.petals {
            let start = petal * i as f32;
            let left = self.center.translate_along(start, self.radius);
            let right = self.center.translate_along(start + petal, self.radius);
            canvas.cubic_to(left, right, self.center);
        }
        canvas.close_path();
    }
}
```

Now you can fill and stroke it:

```rust
let flower = Flower {
    center: world.center(),
    radius: 250.,
    petals: 7,
};

canvas.set_color_alpha(LinSrgb::new(1., 0., 1.), 0.3);
canvas.paint(Filled(flower));
canvas.set_color(LinSrgb::new(1., 0., 1.));
canvas.paint(Stroked {
    width: 2.,
    element: flower,
});
```

![A flower with seven petals, filled with light magenta and outlined in magenta.](basics-flower.png)

`Filled` and `Stroked` paint the path that `paint` leaves on the canvas. For a pattern with several paths or colors, set the colors and paint each part inside `paint`, and pass the value to `canvas.paint` without a wrapper.
