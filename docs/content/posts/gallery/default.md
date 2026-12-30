---
title: Gallery
date: 2026-12-28
lead: Eight illustrations, with the code that paints them.
tags: [docs, gallery]
cover: gallery-downpour.png
cover_alt: "A dense tangle of black, white and colored paint on raw canvas."
cover_hidden_in_single: true
gallery_layout: true
toc: false
menu:
  order: 11
---

Each picture is an example in the [accent-paintr repository](https://github.com/zoosky/accent-paintr). To paint it yourself, clone the repository and run the command of the picture in its root folder. The image is saved in the folder `out`.

Change the seed to get a picture of your own.

### Estuary

Layers of warped noise, cut into flat colors like water over sandbanks. A single fragment shader paints it. [Source](https://github.com/zoosky/accent-paintr/tree/main/examples/gallery_estuary)

![Flowing bands of flat color, like water over sandbanks.](gallery-estuary.png)

```bash
cargo run --release --example gallery_estuary -- \
  --width 800 --height 1000 --seed 0 --frames 1 --output out
```

### Anemone

5,200 threads wander outwards from a ring and change color on the way. [Source](https://github.com/zoosky/accent-paintr/blob/main/examples/gallery_anemone.rs)

![Thousands of fine threads that spread out from a ring.](gallery-anemone.png)

```bash
cargo run --release --example gallery_anemone -- \
  --width 800 --height 1000 --seed 0 --frames 1 --output out
```

### Strata

Islands of layered rock, with contour lines around them. [Source](https://github.com/zoosky/accent-paintr/blob/main/examples/gallery_strata.rs)

![Layered islands surrounded by contour lines.](gallery-strata.png)

```bash
cargo run --release --example gallery_strata -- \
  --width 800 --height 1000 --seed 0 --frames 1 --output out
```

### Boulevard

A canvas divided again and again by black lines, in the style of Piet Mondrian. [Source](https://github.com/zoosky/accent-paintr/blob/main/examples/gallery_boulevard.rs)

![Black lines on white, with a few red, blue and yellow fields.](gallery-boulevard.png)

```bash
cargo run --release --example gallery_boulevard -- \
  --width 800 --height 1000 --seed 2 --frames 1 --output out
```

### Two Faces

A portrait seen from the front and from the side at once, in the style of Pablo Picasso's cubism. [Source](https://github.com/zoosky/accent-paintr/blob/main/examples/gallery_two_faces.rs)

![A cubist portrait made of flat, angular planes.](gallery-two-faces.png)

```bash
cargo run --release --example gallery_two_faces -- \
  --width 800 --height 1000 --seed 0 --frames 1 --output out
```

### Squall

Fishing boats dissolve in mist and light, in the style of J. M. W. Turner's late seascapes. A single fragment shader paints it. [Source](https://github.com/zoosky/accent-paintr/tree/main/examples/gallery_squall)

![Fishing boats in a stormy sea, almost lost in golden mist.](gallery-squall.png)

```bash
cargo run --release --example gallery_squall -- \
  --width 800 --height 1000 --seed 2 --frames 1 --output out
```

### Downpour

Paint poured and flung over raw canvas, in the style of Jackson Pollock's drip paintings. [Source](https://github.com/zoosky/accent-paintr/blob/main/examples/gallery_downpour.rs)

![A dense tangle of black, white and colored paint on raw canvas.](gallery-downpour.png)

```bash
cargo run --release --example gallery_downpour -- \
  --width 800 --height 1000 --seed 0 --frames 1 --output out
```

### Vesper

Soft fields of color that float on a ground of sand, in the style of Mark Rothko's color field paintings. A fragment shader brushes them on in thin coats and leaves traces of pencil, and other seeds bring other colors and grounds. [Source](https://github.com/zoosky/accent-paintr/tree/main/examples/gallery_vesper)

![Soft-edged fields of orange, yellow and dark plum on a sand-colored ground.](gallery-vesper.png)

```bash
cargo run --release --example gallery_vesper -- \
  --width 800 --height 1000 --seed 6 --frames 1 --output out
```
