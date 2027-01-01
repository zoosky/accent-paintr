---
title: "Scripts for paintings"
uid: 01a2c3b3-2a97-710f-97a6-e3c16626cf6b
alias: f036
state: "in_progress"
priority: "high"
complexity: "high"
epic: "e009"
date: 2026-12-29
lead: "Paint from a short program inside of a code block."
dependencies: ["f030"]
acceptance:
  - text: "A `paintr` code block with a script gives a picture in `accent build` and `accent serve`"
    done: true
  - text: "A script cannot read files, the network, the clock or the environment"
    done: true
  - text: "The same script and seed give the same bytes on macOS and Linux"
    done: true
  - text: "A script that is too much work stops with its line, always at the same place"
    done: true
  - text: "Each mistake gives the line in the code block and the position"
    done: true
  - text: "A script that uses all memory gives an error, and the next picture still works"
    done: true
  - text: "The desktop tool paints the same file, with `--watch`"
    done: true
file_refs: []
related: ["d005", "f020", "f022", "f024", "f037"]
---

## Overview

````markdown
```paintr
title: The quiet hours before a storm
place: top-left
seed: 42
---
background("#0b1020");

for i in 0..60 {
    let y = 390 + i * 4;
    let wave = [];
    for x in 0..61 {
        wave.push([x * 20, y + noise(x * 0.2, i * 0.3) * 8]);
    }
    curve(wave, "#4e8098", 1.2, 0.5);
}

title("#f4efe6");
```
````

The lines above `---` are a recipe as in f024. Without a script, the block needs a `style`. With a script, the script is the style, and `style` and `preset` are not permitted.

## Motivation

A painting is Rust code today. That is right for the desktop tool, but an editor and an agent cannot compile it. A script runs at once.

## Scope

In scope:

- The engine that d005 chooses, inside of the plugin
- Limits for work, shapes, memory and the length of the script
- A way to run a script file with the desktop tool, to see changes at once

Out of scope:

- Scripts instead of Rust for large works. A script is slower and has no shaders
- Several files, or code from other pages

## Design

The script fills the same canvas as a painting in Rust. So SVG (f022) and JPEG (f023) work without extra code.

**The place of the title.** It is a line of the recipe: `place: top-left`. The first design had it in the call `title`. But the script has to know the box of the title before it starts, see f037. Thus the call only sets the color.

**Limits.** Count the work and not the time, so that a picture never works on one computer and fails on another. The test needed a limit above 5 million operations for a picture with wind around houses, and 30 million were enough. The worst script then took 1.7 s in the sandbox, below the 5 s that Accent gives a code block. An endless list ran into the limit of the sandbox first, because Rhai measures the list at each step.

The limits are now 30 million steps, 20,000 shapes with 500,000 points, 30,000 values in a list and 50,000 characters. The plugin also has limits for the time (3 s) and the memory (32 MB). These two only stop a script that the other limits do not find, such as one that copies a large list many times.

Rhai has a function `sleep`, which no limit can stop. Thus a script gets an error when it calls it. The search for the art behind the title also obeys the limit for the time.

**The same numbers everywhere.** The plugin contains its own `sin` and `cos`, so they do not depend on the computer. The desktop tool now uses the same functions, from the crate `libm`. The operator `**` also uses them. It starts at the left, so `2 ** 3 ** 2` is 64.

`tests/shared/script.svg` is a picture with all calls. macOS, Linux and WebAssembly give the same bytes. CI compares them after each change.

**The desktop tool.** The new program `accent-paintr` paints a recipe file. With `--watch`, it starts again when the file changes. The options of the command line are stronger than the lines of the recipe.

**Versions.** Scripts stay in articles for years. The recipe can have `version: 1`. Without it, a new block means the current version. A call never changes its meaning within a version.

## Open Questions

- Does the preview of the editor show the code blocks of plugins while somebody writes? It uses the same steps as the page, but this is not tested.
