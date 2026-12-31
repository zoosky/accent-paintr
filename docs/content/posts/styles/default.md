---
title: Styles
date: 2026-12-31
lead: Finished designs for illustrations, with your title and your photo.
tags: [docs, core]
cover: rings.jpg
cover_alt: "Fine red and blue arcs on dark blue, around a point next to a title."
cover_hidden_in_single: true
menu:
  order: 11
---

A style is a finished design. You give it a title, and it makes a picture. The style selects the size and the place of the title, and people can always read it. All styles work with a photo and without one.

A [recipe](/posts/other-programs) with a style has only a few lines:

```yaml
style: rings
title: The quiet hours before a storm
note: By Ágnes Jäger
```

![Fine red, blue and white arcs on dark blue. They go around a point next to the title "The quiet hours before a storm".](rings.jpg)

## The Four Styles

`rings` paints fine arcs around a point next to the title. With a photo, the arcs are on top of it, in a color of the photo.

`field` paints lines that flow around the title. With a photo, the lines have its colors:

```yaml
style: field
title: A house at the end of the road
color: "#2f7f86"
```

![Many thin green and brown lines on warm white. They flow around the title "A house at the end of the road".](field.jpg)

`strokes` paints a photo again with brush strokes. Without a photo, it paints large strokes in the colors of the set:

```yaml
style: strokes
title: Market day
photo: vegetables.jpg
```

![Vegetables at a market, painted with brush strokes. The white title "Market day" is at the lower left.](strokes.jpg)

`blocks` paints simple shapes, like a printed poster. With a photo, the shapes show it in two colors:

```yaml
style: blocks
title: Why every harbor counts its boats
photo: windsurfer.jpg
```

![Circles, triangles and squares beside the title "Why every harbor counts its boats". Many of them show parts of a photo with a windsurfer, in dark red and white.](blocks.jpg)

Photos: © 2026 Zoo Sky. All rights reserved.

## Parameters

Each style has these parameters. You can change the style of a recipe, and these lines continue to work:

- `title` is the text in large letters
- `note` is a second line, such as the name of the author
- `photo` is the name of a photo
- `description` tells people who cannot see the picture what it shows
- `color` is the main color, for example the color of your website
- `colors` is the set of colors: `auto`, `paper`, `night`, `color` or `soft`

With `auto`, each style uses the set that is best for it, and a photo keeps its colors. The other sets show the photo in two colors. Thus all pictures of a website can have the same look.

Each style also has its own parameters:

- `rings` has `rings`, the number of arcs, and `gaps`, how much of them is missing
- `field` has `lines`, how many lines are side by side, and `bend`, how much they bend
- `strokes` has `mark`, which is `strokes`, `dots` or `lines`, and `detail`, how much of the photo you can see
- `blocks` has `shapes`, which is `round`, `angular` or `mixed`, and `rows`, how many shapes are side by side

`rings`, `field` and `strokes` also have `thickness`. Lines with a `thickness` of 2 are twice as thick. In `field`, thick lines are also further apart.

Another `seed` gives another picture with the same design.

## A Series of Articles

A preset is a name for some values of a style. Use the same `style`, `preset` and `color` for all articles of a series. Then change only `title`, `note` and `photo`:

```yaml
style: field
preset: bold
title: What the glacier tells us
note: Part 2
color: "#2f7f86"
```

![Thick white, light blue and dark lines on green. They flow around the bold title "What the glacier tells us".](series.jpg)

Each style has the same three presets:

- `calm` has few shapes or lines, and light colors
- `bold` has large shapes or thick lines, on the main color
- `fine` has many small shapes or thin lines, on a light ground

Your own lines are stronger than the preset. For example, add `colors: night` to `preset: bold` for a dark ground.

Without a `seed`, the title selects the random numbers. Thus each article gets its own picture.

## Tall Pictures

For short videos and stories, set `width: 1080` and `height: 1920`. The program that shows them puts its texts and buttons on top of the picture. Thus a tall picture has its title in the free space in the middle, and a larger `note`. Very long texts do not fit there, so they use the whole picture.

These are pictures without movement. Use them as a cover or as a background.

The longer side of a picture can be at most 10 times the shorter side.

## In Your Program

`styles::all` returns the four styles for recipes. It uses your font for the titles, because the crate does not contain one:

```rust
let options = RecipeOptions {
    photos: &load,
    ..RecipeOptions::default()
};
styles::all(fonts).paint(recipe, &options)
```

You can also add your own paintings with `add`, and presets for them with `preset`.

## The Fonts of Your Website

Pictures look best with the same fonts as the text around them. `Font::load` reads the WOFF2 files of a website. If a file has all weights, `with_weight` selects one, as `font-weight` in CSS:

```rust
let font = Font::load(format!("{folder}/instrument-sans/latin.woff2"))?;
Ok(styles::Fonts {
    title: font.with_weight(700.)?,
    note: font,
})
```

The picture of the series above has the fonts of this website. If your headings have a different font, load it for `title`.

Files for websites often contain only the letters of some languages. If a letter is missing, you get an error that names it. Then load the complete font file.

## Descriptions and File Sizes

`picture.description()` returns a text for people who cannot see the picture. Use it as the `alt` text of a JPEG file. In an SVG file for a web page, screen readers find it without more work. The program does not know what a photo shows, so write a `description` for pictures with a photo.

`field` and `strokes` need the pixels of a photo. If the photo is only a link, they give an error. Pictures with many lines or strokes are large as SVG files, so save them as JPEG files.

## In the Desktop Tool

Each style is also a painting for the preview, where you can change its parameters with sliders:

```rust
let (options, look) = Options::with_parameters::<styles::Rings>();
run_fn_with(options, look, |_gpu, world, look, rng| {
    let font = Font::from_bytes(include_bytes!("docs_text/InstrumentSans.ttf"))?;
    styles::rings(&styles::Fonts::from(&font), world, look, rng)
})
```

To try the four styles, clone the repository and run one of the examples `style_rings`, `style_field`, `style_strokes` and `style_blocks`:

```bash
cargo run --release --example style_blocks -- --width 1200 --height 630 --title "Market day"
```

When a picture is good, press **C** to copy its recipe. Then replace the name of the style, because the preview uses the name of the program.
