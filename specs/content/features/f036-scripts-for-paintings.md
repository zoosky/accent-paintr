---
title: "Scripts for paintings"
uid: 01a2c3b3-2a97-710f-97a6-e3c16626cf6b
alias: f036
state: "proposed"
priority: "high"
complexity: "high"
epic: "e009"
date: 2026-12-29
lead: "Paint from a short program inside of a code block."
dependencies: ["f030"]
acceptance:
  - text: "A `paintr` code block with a script gives a picture in `accent build` and `accent serve`"
    done: false
  - text: "A script cannot read files, the network, the clock or the environment"
    done: false
  - text: "The same script and seed give the same bytes on macOS and Linux"
    done: false
  - text: "A script that is too much work stops with its line, always at the same place"
    done: false
  - text: "Each mistake gives the line in the code block and the position"
    done: false
  - text: "A script that uses all memory gives an error, and the next picture still works"
    done: false
  - text: "The desktop tool paints the same file, with `--watch`"
    done: false
file_refs: []
related: ["0005", "f020", "f022", "f024", "f037"]
---

## Overview

````markdown
```paintr
title: The quiet hours before a storm
seed: 42
---
background("#0b1020");

for i in 0..60 {
    let y = 390 + i * 4;
    let wave = [];
    for x in 0..61 {
        wave.push([x * 20, y + noise(x * 0.2, i * 0.3) * 8]);
    }
    line(wave, "#4e8098", 1.2, 0.5);
}

title("top left", "#f4efe6");
```
````

The lines above `---` are a recipe as in f024. Without a script, the block needs a `style`. With a script, the script is the style.

## Motivation

A painting is Rust code today. That is right for the desktop tool, but an editor and an agent cannot compile it. A script runs at once.

## Scope

In scope:

- The engine that 0005 chooses, inside of the plugin
- Limits for work, shapes, memory and the length of the script
- A way to run a script file with the desktop tool, to see changes at once

Out of scope:

- Scripts instead of Rust for large works. A script is slower and has no shaders
- Several files, or code from other pages

## Design

The script fills the same canvas as a painting in Rust. So SVG (f022) and JPEG (f023) work without extra code.

**Limits.** Count the work and not the time, so that a picture never works on one computer and fails on another. The test needed a limit above 5 million operations for a picture with wind around houses, and 30 million were enough. The worst script then took 1.7 s in the sandbox, below the 5 s that Accent gives a code block. An endless list ran into the limit of the sandbox first, because Rhai measures the list at each step. Find a limit for lists that gives an error with a line.

**The same numbers everywhere.** The plugin contains its own `sin` and `cos`, so they do not depend on the computer. The desktop tool uses those of the system. Compare the bytes in a test, and use the same functions if they differ.

**Versions.** Scripts stay in articles for years. The recipe can have `version: 1`. Without it, a new block means the current version. A call never changes its meaning within a version.

## Open Questions

- Does the preview of the editor show the code blocks of plugins while somebody writes? It uses the same steps as the page, but this is not tested.
