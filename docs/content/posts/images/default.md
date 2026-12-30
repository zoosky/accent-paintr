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
let photo = Image::load(file)?.covering(world.rect());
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

### Changing the Colors

A `Look` changes all colors of an image. With the same look, photos from different cameras become a series:

```rust
let looks = [
    Look::gray(1.),
    Look::tint(hex(0xffb46a), 0.8),
    Look::duotone(hex(0x101848), hex(0xffd696), 1.),
    Look::shade(hex(0x101848), 0.7),
];
let photos = looks.map(|look| photo.with_look(look).covering(world.rect()));
```

- `duotone` shows dark parts in the first color and bright parts in the second color
- `gray` removes the colors
- `tint` shows the photo as if it is behind colored glass
- `shade` covers the photo with a color, for example to make it darker behind a title

The last number is the strength, from 0 to 1. `then` puts a second look on top of the first one.

`colors` finds the main colors of an image. The first color is the most frequent one. Use them for the shapes and letters on top of a photo:

```rust
let colors = photo.image.colors(5)?;
```

![A picture in five stripes: with its own colors, gray, tinted orange, in two colors, and covered with dark blue. Five circles show its main colors.](looks.png)

An SVG file contains the original image one time, and a filter for each look. For this reason, a look also works on an image that is only a link.

### A Title on a Photo

`title` finds a place for a title on a photo. People can read it there, also on a photo with many details:

```rust
let options = PlaceOptions::new(&world);
let title = photo.title(&world, &font, "The quiet hours before a storm", &options)?;
```

It compares the places at the edges and in the middle, and selects a calm one. Then it selects light or dark letters. If the contrast is too low, it adds a shade behind the title. Paint the photo first, then the shade, and the letters at the end:

```rust
canvas.paint(title.shade.clone());
canvas.set_color(title.color);
canvas.paint(Filled(title.title.clone()));
```

![A windsurfer on the sea at sunset. The white title is in the clouds, where the photo is darker, and does not cover the sail.](photo-title.jpg)

Photo: © 2026 Zoo Sky. All rights reserved.

You can change the options:

- `place` sets the place, for example `Some((Align::Left, VerticalAlign::Top))`. The contrast stays the same
- `margin` is the distance to the edges
- `style` is the `TitleStyle`, with the sizes and the note
- `light` and `dark` are the two colors that the letters can have
- `contrast` is 4.5, the value that WCAG gives for normal text
- `art` contains the colors of shapes that you paint between the photo and the shade

The same photo and title always get the same place. The function does not know what the photo shows. If a title covers a face, set the place.

An image that is only a link has no pixels to compare. Its title goes to the lower left, and its shade is sufficient for all photos.

### Painting a Photo With Strokes

`strokes` paints a photo again with brush strokes in its colors:

```rust
let options = StrokeOptions {
    detail: 0.5,
    calm: Some(title.title.bounds()),
    ..StrokeOptions::new(&world)
};
let strokes = photo.strokes(&world, &options, rng)?;
```

Large strokes come first and cover the full photo. Smaller strokes follow where the photo has details. All strokes follow the edges in the photo. Another seed gives other strokes.

Paint the strokes as an alternative to the photo:

```rust
canvas.paint(strokes.clone());
```

![Vegetables at a market, painted with wide brush strokes. The strokes behind the white title at the lower left are large and calm.](photo-strokes.jpg)

Photo: © 2026 Zoo Sky. All rights reserved.

You can change the options:

- `mark` is `Mark::Strokes`, `Mark::Dots` or `Mark::Lines`
- `size` is the width of the largest strokes
- `detail` goes from 0, for only the largest strokes, to 1, for nearly a photo
- `limit` is the maximum number of strokes, 60,000 if you do not set it. The strokes that change the picture the least are left out
- `calm` is a place without small strokes, such as the space of a title

For finer strokes, increase `detail`. The sky and other calm parts keep their large strokes. To make all strokes finer, decrease `size` also.

The strokes are always opaque. Where an image has an opacity below one half, there are no strokes.

The strokes need the pixels of the photo, so an image that is only a link gives an error. SVG files contain each stroke and become large. For a web page, save the picture as a JPEG file.

### Quality

At its own size, an image keeps the exact color of each pixel. For printing, choose an image with enough pixels, because a larger scale does not add details.

The colors are read as sRGB. Photos with another color profile, such as Display P3, look a bit pale. Convert them to sRGB first.

SVG files contain the whole image, so they can become large. Where a photo was taken and other data from the camera are left out.
