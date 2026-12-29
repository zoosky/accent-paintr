---
title: Text
date: 2026-12-29
lead: Paint letters as paths.
tags: [docs, paths]
cover: text.png
cover_alt: "Letters painted as paths."
cover_hidden_in_single: true
menu:
  order: 6
---

A `Font` turns a line of text into paths. Load it when you set up the painting:

```rust
let font = Font::from_bytes(include_bytes!("InstrumentSans.ttf"))?;
let title = font.text("Voyage", 130.)?.at(world.center(), Align::Center);
```

`include_bytes!` makes the font a part of your program. `Font::load` reads it from a file each time the painting starts. TTF and OTF files work. accent-paintr never uses the fonts of your system, so a painting looks the same on every computer.

130 is the font size, as in other programs. Capital letters are lower than that, and `capital_height` tells you how high they are.

`at` puts the left end, the center or the right end of the text at a point. The point is on the line that the letters stand on.

### Filling and Stroking

A text is a path like any other shape:

```rust
canvas.set_color(LinSrgb::new(0., 0., 0.));
canvas.paint(Stroked {
    width: 5.,
    element: title.clone(),
});
canvas.set_color(LinSrgb::new(1., 0., 1.));
canvas.paint(Filled(title.clone()));
```

![The word Voyage in magenta with a black outline, and a line of black letters that are turned like a wave.](text.png)

Stroke first and fill on top, as here. Many fonts build letters from parts that overlap, and the stroke goes around each part.

### Single Letters

`letters` returns the letters of a text. You can move, turn and scale each one, and the whole text as well:

```rust
for letter in wave.letters() {
    let turn = Angle::radians((letter.center().x / 40.).sin() * 0.4);
    canvas.paint(Filled(letter.clone().rotate(letter.center(), turn)));
}
```

To change the shape of a letter, `outline` returns its lines and curves. Fill them with `Filled(Joined(...))`, or the places where parts overlap become holes.

### Limits

- A text is a single line. Paint one text for each line
- If the font does not have a character, `text` returns an error that names it
- Do not mix scripts that are written from left to right and from right to left in one text
- Emoji fonts that hold images instead of outlines give an error
- Fonts with several weights in one file are painted in their default weight
