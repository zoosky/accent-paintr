---
title: Scripts
date: 2027-01-01
lead: Paint your own picture in an article, without Rust.
tags: [docs, plugin]
cover: cover.jpg
cover_alt: "Thin wave lines in blue and orange on a dark ground, with a title above them."
cover_hidden_in_single: true
menu:
  order: 13
---

A [style](/posts/styles) is a finished design. With a script, you make your own design. A script is a short program in a [recipe](/posts/other-programs#recipes), and the plugin for [Accent CMS](/posts/accent-cms) paints it at once.

````markdown
```paintr
title: The quiet hours before a storm
place: top-left
seed: 42
---
background("#0b1020");

for i in 0..60 {
    let y = 330 + i * 5;
    let wave = [];
    for x in 0..61 {
        wave.push([x * 20, y + noise(x * 0.15, i * 0.25) * (70 - i)]);
    }
    curve(wave, mix("#4e8098", "#f6c177", i / 90.0), 1.5, 0.7);
}
title("#f4efe6");
```
````

```paintr
title: The quiet hours before a storm
place: top-left
seed: 42
---
background("#0b1020");

for i in 0..60 {
    let y = 330 + i * 5;
    let wave = [];
    for x in 0..61 {
        wave.push([x * 20, y + noise(x * 0.15, i * 0.25) * (70 - i)]);
    }
    curve(wave, mix("#4e8098", "#f6c177", i / 90.0), 1.5, 0.7);
}
title("#f4efe6");
```

The lines above `---` are the recipe. The script is below this line, and it replaces the `style`. Its language is [Rhai](https://rhai.rs), which is similar to Rust and JavaScript.

The plugin painted each picture on this page. Version 0.1.0 of the plugin does not know scripts. Use a later version.

## The Recipe Lines

All lines are optional:

- `title` and `note` are the texts in the picture.
- `place` sets where the title is, such as `top-left`, `center` or `bottom-right`.
- `weight` sets the weight of the title: `normal` or `bold`.
- `photo` is the name of a photo in the folder of the article.
- `description` tells people who cannot see the picture what it shows.
- `seed`, `width` and `height` are the same as for a style.
- `version: 1` is the version of the calls. A call does not change its function in a version.

## The Calls

`W` is the width of the picture, and `H` is the height. They are 1200 and 630 if the recipe does not set them. `x` goes to the right, and `y` goes down. New shapes cover the shapes below them.

You can leave out the arguments in square brackets. The width of a line and the opacity are then 1.

| Call | What it does |
| --- | --- |
| `background(color)` | Fills the whole picture |
| `photo()` | Shows the photo from the line `photo` of the recipe in the whole picture |
| `line(points, color, [width], [opacity])` | A line with corners through a list of points, such as `[[0, 0], [200, 90]]` |
| `curve(points, color, [width], [opacity])` | A smooth line through a list of points |
| `polygon(points, color, [opacity])` | A filled shape with these corners |
| `circle(x, y, radius, color, [opacity])` | A filled circle |
| `rect(x, y, width, height, color, [opacity])` | A filled rectangle. `x` and `y` are its upper left corner |
| `random([from, to])` | A random number between two numbers, or from 0 to 1. The same seed gives the same numbers |
| `noise(x, [y])` | A smooth random value from -1 to 1. Use small steps, such as `noise(x * 0.004)` |
| `pick(list)` | A random element of a list |
| `mix(color, color, amount)` | A color between two colors. The amount 0 gives the first one, and 1 the second one |
| `palette(color)` | A list of 6 colors that suit this one: 5 tones from dark to bright, and a contrast color |
| `title([color])` | Sets the color of the title, and returns its box with `x`, `y`, `w` and `h`. The picture always paints the title last, also without this call |
| `free(x, y)` | Whether a point is away from the title |

Write a color as a text, such as `"#4e8098"`.

## The Title Stays Readable

The title is always the last thing that the plugin paints. If the art behind it is too bright or too dark, the plugin puts a soft shade on the art. The contrast is then a minimum of 4.5 to 1. The script does not have to do this.

Without the call `title`, the plugin selects a color for the letters. Use `free(x, y)` to keep small shapes away from the title:

````markdown
```paintr
title: Every star has a name
note: A walk through the summer sky
place: left
---
background("#101430");

for i in 0..500 {
    let x = random(0, W);
    let y = random(0, H);
    if free(x, y) {
        circle(x, y, random(0.6, 2.4), "#f4ecd2", random(0.3, 1));
    }
}

// A group of stars, joined by thin lines
let stars = [[800, 130], [880, 210], [960, 190], [1010, 300], [930, 380], [1040, 470], [1110, 440]];
line(stars, "#9db4ff", 1.5, 0.6);
for star in stars {
    circle(star[0], star[1], 14, "#9db4ff", 0.2);
    circle(star[0], star[1], 5, "#ffffff");
}
```
````

```paintr
title: Every star has a name
note: A walk through the summer sky
place: left
---
background("#101430");

for i in 0..500 {
    let x = random(0, W);
    let y = random(0, H);
    if free(x, y) {
        circle(x, y, random(0.6, 2.4), "#f4ecd2", random(0.3, 1));
    }
}

// A group of stars, joined by thin lines
let stars = [[800, 130], [880, 210], [960, 190], [1010, 300], [930, 380], [1040, 470], [1110, 440]];
line(stars, "#9db4ff", 1.5, 0.6);
for star in stars {
    circle(star[0], star[1], 14, "#9db4ff", 0.2);
    circle(star[0], star[1], 5, "#ffffff");
}
```

## Functions and Colors

`palette` makes six colors from one color. `pick` takes one of them:

````markdown
```paintr
title: A garden on the fourth floor
place: bottom-left
seed: 5
---
let colors = palette("#2f7f46");
background(colors[4]);

fn leaf(x, y, length, angle, color) {
    let along = [cos(angle) * length, sin(angle) * length];
    let side = [-along[1] * 0.25, along[0] * 0.25];
    let middle = [x + along[0] * 0.5, y + along[1] * 0.5];
    polygon([
        [x, y],
        [middle[0] + side[0], middle[1] + side[1]],
        [x + along[0], y + along[1]],
        [middle[0] - side[0], middle[1] - side[1]],
    ], color, 0.9);
}

for plant in 0..11 {
    let x = 60 + plant * 110;
    let sway = random(-60, 60);
    let stem = [];
    for i in 0..9 {
        let part = i / 8.0;
        stem.push([x + sway * part ** 2, -10 + part * random(230, 260)]);
    }
    curve(stem, colors[1], 4);
    for i in 1..9 {
        let point = stem[i];
        let color = pick([colors[1], colors[2], colors[3], colors[5]]);
        leaf(point[0], point[1], 70 - i * 3, random(0.2, 1), color);
        leaf(point[0], point[1], 70 - i * 3, PI - random(0.2, 1), color);
    }
}
```
````

```paintr
title: A garden on the fourth floor
place: bottom-left
seed: 5
---
let colors = palette("#2f7f46");
background(colors[4]);

fn leaf(x, y, length, angle, color) {
    let along = [cos(angle) * length, sin(angle) * length];
    let side = [-along[1] * 0.25, along[0] * 0.25];
    let middle = [x + along[0] * 0.5, y + along[1] * 0.5];
    polygon([
        [x, y],
        [middle[0] + side[0], middle[1] + side[1]],
        [x + along[0], y + along[1]],
        [middle[0] - side[0], middle[1] - side[1]],
    ], color, 0.9);
}

for plant in 0..11 {
    let x = 60 + plant * 110;
    let sway = random(-60, 60);
    let stem = [];
    for i in 0..9 {
        let part = i / 8.0;
        stem.push([x + sway * part ** 2, -10 + part * random(230, 260)]);
    }
    curve(stem, colors[1], 4);
    for i in 1..9 {
        let point = stem[i];
        let color = pick([colors[1], colors[2], colors[3], colors[5]]);
        leaf(point[0], point[1], 70 - i * 3, random(0.2, 1), color);
        leaf(point[0], point[1], 70 - i * 3, PI - random(0.2, 1), color);
    }
}
```

The letters `W`, `H` and `PI` also work in a function. Other variables from outside do not.

## A Photo

`photo()` shows the photo from the recipe. Paint on top of it:

````markdown
```paintr
title: What the lake keeps
photo: lake.jpg
place: top-left
---
photo();
for ring in 0..14 {
    let size = 15 + ring * 16;
    let points = [];
    for i in 0..41 {
        let angle = i * PI / 20;
        points.push([1040 + cos(angle) * size, 490 + sin(angle) * size * 0.2]);
    }
    curve(points, "#ffffff", 2, 0.8 - ring * 0.05);
}
```
````

```paintr
title: What the lake keeps
photo: lake.jpg
place: top-left
---
photo();
for ring in 0..14 {
    let size = 15 + ring * 16;
    let points = [];
    for i in 0..41 {
        let angle = i * PI / 20;
        points.push([1040 + cos(angle) * size, 490 + sin(angle) * size * 0.2]);
    }
    curve(points, "#ffffff", 2, 0.8 - ring * 0.05);
}
```

Photo: © 2026 Zoo Sky. All rights reserved.

## The Language

- Rhai does not have `a ? b : c`. Write `if a { b } else { c }`.
- `7 / 2` is 3, because the two numbers are whole numbers. Write `7.0 / 2` to get 3.5.
- Write `sin(x)`, `sqrt(x)`, `abs(x)`, `floor(x)`, `min(a, b)` and `x ** 2`. Angles are in radians.
- The place in a list is a whole number: `list[x.to_int()]`.

The [book about Rhai](https://rhai.rs/book/) has all other parts of the language.

If there is a mistake, the page shows a message with the line of the code block. The message also shows a correct example.

## Limits

A script cannot read files, the clock or the network. It has these limits:

- 30 million steps
- 20,000 shapes with 500,000 points
- 30,000 values in a list. A point has three values.
- 50,000 characters

The plugin counts the steps and not the time. Thus a picture that works on your computer also works on other computers. Only a very slow script, or one that fills about 32 MB of memory, gets a different message.

## Preview on Your Computer

The desktop tool paints the same file. Write the recipe without the lines with the three backticks into a file, and start the preview:

```bash
git clone https://github.com/zoosky/accent-paintr
cd accent-paintr
cargo run --release -- storm.paintr --watch
```

When you save the file, the preview shows the new picture. If there is a mistake, the terminal shows it, and the preview waits for your correction.

All options of [Running a Painting](/posts/running-a-painting) work too. With `--output`, the tool saves a file:

```bash
cargo run --release -- storm.paintr --output pictures --scale 4
```
