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

`include_bytes!` makes the font a part of your program. `Font::load` reads it from a file each time the painting starts. TTF, OTF, WOFF and WOFF2 files work. accent-paintr never uses the fonts of your system, so a painting looks the same on every computer.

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

### Titles

A `Title` gets a space instead of a font size. It finds the places where the lines break, and the largest letters that fit:

```rust
let title = font.title(
    &look.title,
    space,
    &TitleStyle {
        note: Some(look.note),
        ..TitleStyle::new(&world)
    },
)?;
```

`space` is a `Rect`. `TitleStyle::new` selects sizes for the picture. The largest letters are a fifth of its shorter side. The smallest ones are 4 % of its width, so that people can read them on a phone.

You can change each part of the style:

- `align` and `vertical` select the side of the space where the title is
- `smallest`, `largest` and `lines` are the limits for the size and the number of lines
- `line_height` is the distance between two lines, as a part of the font size
- `note` is a second text in one line, for example the name of the author. `note_size` and `note_above` change its size and its place

The lines get a similar length. A line does not have only one short word, unless the letters would become much smaller. Use a no-break space (`\u{a0}`) between two words that must stay together. Some scripts, such as Japanese, have no spaces. Put a zero-width space (`\u{200b}`) at each place where a line can end.

`bounds` returns the space that the title uses. Your painting can react to it:

```rust
// The arcs start at the top right corner of the title.
let used = title.bounds();
let corner = used.bottom_left + V2::new(used.width, used.height);
```

`outline` returns the lines and curves of all letters. You can also stroke the title, to keep the art away from it:

```rust
// A line around the letters keeps the arcs away from them.
canvas.set_color(hex(0x0b1020));
canvas.set_line_corners(LineCorners::Round);
canvas.paint(Stroked {
    element: title.clone(),
    width: title.size() / 3.,
});
```

![The title "The quiet hours before a storm" in a light color on dark blue. Thin orange arcs start at its corner and stop before the letters.](title.png)

A title that is too long gives an error. The error tells you how many characters have space.

### Limits

- A text is a single line. For more lines, use a title
- If the font does not have a character, `text` returns an error that names it
- Do not mix scripts that are written from left to right and from right to left in one text
- Emoji fonts that hold images instead of outlines give an error
- Fonts with several weights in one file are painted in their default weight. `with_weight` selects another one, such as 700 for bold
