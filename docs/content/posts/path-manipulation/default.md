---
title: Path Manipulation
date: 2026-12-28
lead: Move, distort and subdivide polygons.
tags: [docs, paths]
cover: path-manipulation-transforms.png
cover_alt: "Shapes that are moved and turned."
cover_hidden_in_single: true
menu:
  order: 5
---

To change a path point by point, use a [Polygon](https://github.com/zoosky/accent-paintr/blob/main/accent-paintr-core/src/forms/polygon.rs). You can make one from any iterator over points. An `Ngon` is such an iterator:

```rust
let square = Polygon::from(Ngon::square(world.center(), 200.));
canvas.paint(Filled(square));
```

![A filled square.](path-manipulation-square.gif)

### Moving, Turning and Scaling

These methods take a shape and return the changed one:

- `translate` moves it by a vector, and `translate_along` by an angle and a distance
- `rotate` turns it counterclockwise around a point
- `scale` makes it larger or smaller around its own center

This code moves a triangle up, and paints twelve copies around the center:

```rust
let triangle = Polygon::from(Ngon::triangle(world.center(), 60.));
let top = triangle.translate(V2::new(0., 150.));

for i in 0..12 {
    let size = 1. - i as f32 * 0.07;
    let turn = Angle::degrees(i as f32 * 30.);
    canvas.paint(Stroked {
        width: 2.,
        element: top.clone().scale(size).rotate(world.center(), turn),
    });
}
```

![Twelve triangles in a circle that get smaller counterclockwise.](path-manipulation-transforms.png)

### Distorting with Noise

`vertices` returns the corners of a polygon. You can change them and build a new polygon from the result.

This code moves each corner with [Fbm](https://docs.rs/noise/0.9/noise/struct.Fbm.html) noise. Unlike random numbers, noise changes smoothly, so points that are close together get similar values. The third coordinate changes with time, which animates the shape:

```rust
let fbm = Fbm::<Perlin>::new(world.seed as u32);
let shift_by_timed_noise = |v: P2| {
    let sample_point = P3::new(v.x, v.y, ctx.time.as_secs_f32().sin() / 5.);
    let t = fbm.noise(sample_point) * 60.;
    v.translate(V2::new(t, t))
};

let square = Polygon::from(Ngon::square(world.center(), 200.));
let square = Polygon::from(square.vertices().map(shift_by_timed_noise));

canvas.paint(Filled(square));
```

![A square whose corners move with noise.](path-manipulation-noise.gif)

The noise uses `world.seed`, so it changes with the seed like the rest of the painting.

### Subdividing

A square has only four corners to move. `subdivide` adds a point in the middle of each edge, which doubles their number and keeps the shape. If you subdivide and distort in turns, with less strength each time, you get more interesting shapes:

```rust
let fbm = Fbm::<Perlin>::new(world.seed as u32);
let shift_by_timed_noise = |(v, strength): (P2, f32)| {
    let sample_point = P3::new(v.x / 100., v.y / 100., ctx.time.as_secs_f32().sin() / 2.);
    let t = fbm.noise(sample_point) * strength;
    v.translate(V2::new(t, t))
};

let square = Polygon::from(Ngon::square(world.center(), 200.));
let initial_strength = 15.;
let splotches = std::iter::successors(Some((square, initial_strength)), |(shape, strength)| {
    let next_strength = strength / 1.5;
    let next_shape = Polygon::from(
        shape
            .clone()
            .subdivide()
            .vertices()
            .map(|v| (v, *strength))
            .map(shift_by_timed_noise),
    );

    Some((next_shape, next_strength))
})
.map(|(s, _)| s);

for splotch in splotches.skip(8).take(1) {
    canvas.paint(Filled(splotch));
}
```

![An animated shape like a crumpled cloth.](path-manipulation-cloth.gif)

`std::iter::successors` makes an endless series of shapes, each one from the shape before. `skip(8).take(1)` paints only the ninth, which has 1024 corners.
