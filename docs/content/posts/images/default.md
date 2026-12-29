---
title: Images
date: 2026-12-29
lead: Paint with a photo or drawing, or with its colors.
tags: [docs, images]
cover: image.png
cover_alt: "A painting inside of a circle, with its colors as dots around it."
cover_hidden_in_single: true
menu:
  order: 7
---

An `Image` comes from a PNG or JPEG file. Load it when you set up the painting, and give it a place:

```rust
let file = "docs/content/posts/gallery/gallery-boulevard.png";
let photo = Image::load(&gpu, file)?.covering(world.rect());
```

There are three ways to place an image:

- `covering` fills the whole rectangle. If the proportions are different, a part of the image is outside
- `within` shows the whole image in the middle of the rectangle
- `stretched` changes the proportions of the image to those of the rectangle

`rect` tells you where the image is then. `Image::from_bytes` works with `include_bytes!`, if the image should be a part of your program.

### Painting With an Image

`set_image` replaces the color. Each path shows the part of the image that is behind it:

```rust
canvas.set_image(&photo);
canvas.paint(Filled(Ellipse::circle(ctx.world.center(), 180.)));
```

Outside of the image, nothing is painted. The next `set_color` or `set_shader` ends it.

### Using the Colors

`color_at` returns the color of the image at a point of the painting. This paints a dot for each point of a grid:

```rust
for x in (8..512).step_by(16) {
    for y in (8..650).step_by(16) {
        let center = P2::new(x as f32, y as f32);
        if let Some(color) = photo.color_at(center) {
            canvas.set_color(color.color);
            canvas.paint(Filled(Ellipse::circle(center, 7.)));
        }
    }
}
```

![A picture made of dots, with a circle in the middle that shows the original.](image.png)

### Quality

At its own size, an image keeps the exact color of each pixel. For printing, choose an image with enough pixels, because a larger scale does not add details.

The colors are read as sRGB. Photos with another color profile, such as Display P3, look a bit pale. Convert them to sRGB first.

SVG files contain the whole image, so they can become large. Where a photo was taken and other data from the camera are left out.
