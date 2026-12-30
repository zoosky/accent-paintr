---
title: Path Creation
date: 2026-12-28
lead: Draw a path directly, or build a shape you can keep.
tags: [docs, paths]
cover: path-creation-open.png
cover_alt: "A magenta wave."
cover_hidden_in_single: true
menu:
  order: 4
---

There are two ways to create a path in accent-paintr.

### Immediate

You can draw directly on the canvas. This is simple, but once the path is painted it is gone, and you cannot change or reuse it.

```rust
canvas.move_to(P2::new(430., 225.));
canvas.line_to(P2::new(83., 225.));
canvas.line_to(P2::new(256., 525.));
canvas.close_path();
canvas.set_stroke_width(2.);
canvas.stroke();
```

![A triangle drawn directly on the canvas.](path-creation-immediate.gif)

### Held

You can also describe the path with a value that you can keep, change and paint as often as you like. This code repeats a triangle, and makes each copy a little smaller than the one before:

```rust
let triangle = Ngon::triangle(world.center(), 200.);
let repeated = std::iter::successors(Some(triangle), |t| Some(t.scale(0.9)));

for triangle in repeated.take(15) {
    canvas.paint(Stroked {
        width: 2.,
        element: triangle,
    });
}
```

![Fifteen triangles, one inside the other.](path-creation-held.gif)

accent-paintr has these shapes:

- [Ngon](https://github.com/zoosky/accent-paintr/blob/main/accent-paintr-core/src/forms/ngon.rs), a regular polygon: `Ngon::triangle`, `Ngon::square`, `Ngon::diamond`, or `Ngon::new` with any number of corners. The radius is the distance from the center to the corners
- [Ellipse](https://github.com/zoosky/accent-paintr/blob/main/accent-paintr-core/src/forms/ellipse.rs): `Ellipse::circle` with one radius, or `Ellipse::new` with two
- [Rect](https://github.com/zoosky/accent-paintr/blob/main/accent-paintr-core/src/forms/rect.rs), a rectangle with a bottom left corner, a width and a height. `world.rect()` returns the whole painting
- [Polygon](https://github.com/zoosky/accent-paintr/blob/main/accent-paintr-core/src/forms/polygon.rs), any other shape with straight edges. [Path Manipulation](/posts/path-manipulation) shows what you can do with it

### Open Paths

These shapes are all closed. For a line with two ends, pass points to [FlatIterPath](https://github.com/zoosky/accent-paintr/blob/main/accent-paintr-core/src/path.rs), which joins them:

```rust
let points = (0..=100).map(|i| {
    let x = i as f32 / 100.;
    let y = (x * 4. * PI).sin() * 100.;
    P2::new(x * world.width, world.center().y + y)
});

canvas.paint(Stroked {
    width: 4.,
    element: FlatIterPath::new(points, /*closed=*/ false),
});
```

![A magenta sine wave across the whole width.](path-creation-open.png)

With `true` instead of `false`, the last point is joined to the first.
