---
title: "Pictures without a graphics card"
uid: 01a2c308-b49f-776b-aa47-1fbebd46402a
alias: f023
state: "proposed"
priority: "medium"
complexity: "high"
epic: "e006"
date: 2026-12-29
lead: "Paint JPEG and PNG pictures with the processor only."
dependencies: ["f021", "f022"]
acceptance:
  - text: "A plugin paints a JPEG of 1200 by 630 pixels with less than 32 MiB of memory"
    done: false
  - text: "The same picture takes less than 0.5 s in the sandbox"
    done: false
  - text: "Text, gradients, clips, images and all blend modes work"
    done: false
  - text: "The documented examples look like those of the graphics card, except for differences that are listed"
    done: false
  - text: "The same seed gives the same file, also on another system"
    done: false
file_refs: ["src/raster.rs", "src/render.rs", "tests/render.rs"]
related: ["f017"]
---

## Overview

A second painter in the core that needs no graphics card.

## Motivation

Lists of articles and shared links need an image file, see 0004. Brush strokes from f028 are also too large as SVG: about 420 kB in the test, and 210 kB as JPEG.

## Scope

In scope:

- JPEG and PNG, with the settings inside as in f007
- Smooth edges

Out of scope:

- Shaders. A path with a shader gets its plain color and gives a warning, as in SVG files
- Print sizes. The desktop tool is made for those

## Design

`tiny-skia` paints paths with the processor. The test in e007 went through SVG and `resvg`, which uses `tiny-skia`, and took 120 to 190 ms. That way is short, and SVG and JPEG look the same. Painting the elements directly is faster, but needs its own code for images and clips. Start with `resvg`. The tests of this project use it already, without its text part, which has an old font library.

Colors are the main difference. The graphics card mixes them as light, but SVG in a browser and `resvg` mix them in sRGB. So half transparent paint is a little darker or lighter than in the desktop tool. A picture and its SVG are the same, and that matters more for articles.

## Open Questions

- Should the preview have a switch that shows the colors of the web? A designer would then see what readers see.
