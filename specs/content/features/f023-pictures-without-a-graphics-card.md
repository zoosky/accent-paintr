---
title: "Pictures without a graphics card"
uid: 01a2c308-b49f-776b-aa47-1fbebd46402a
alias: f023
state: "done"
priority: "medium"
complexity: "high"
epic: "e006"
date: 2026-12-29
lead: "Paint JPEG and PNG pictures with the processor only."
dependencies: ["f021", "f022"]
acceptance:
  - text: "A plugin paints a JPEG of 1200 by 630 pixels with less than 32 MiB of memory"
    done: true
  - text: "The same picture takes less than 0.5 s in the sandbox"
    done: true
  - text: "Text, gradients, clips, images and all blend modes work"
    done: true
  - text: "The documented examples look like those of the graphics card, except for differences that are listed"
    done: true
  - text: "The same seed gives the same file, also on another system"
    done: true
file_refs: ["accent-paintr-core/src/pixels.rs", "accent-paintr-core/tests/pixels.rs", "tests/render.rs"]
related: ["f017"]
---

## Overview

A second painter in the core that needs no graphics card.

## Motivation

Lists of articles and shared links need an image file, see d004. Brush strokes from f028 are also too large as SVG: about 420 kB in the test, and 210 kB as JPEG.

## Scope

In scope:

- JPEG and PNG, with the settings inside as in f007
- Smooth edges

Out of scope:

- Shaders. A path with a shader gets its plain color and gives a warning, as in SVG files
- Print sizes. The desktop tool is made for those

## Design

`Picture::image_file` writes the picture as SVG, and `resvg` draws that with `tiny-skia`. So SVG and JPEG look the same. Painting the elements directly would be faster, but needs its own code for images and clips. The library has its own feature, `pixels`, because a plugin that only needs SVG is smaller without it.

`resvg` uses only some pixels of a photo that is shown much smaller. The core makes such a photo smaller first, with the mean color of the pixels.

Large pictures are drawn in parts of 2 MB of SVG, one above the other, because `resvg` reads at most a million nodes at once. It also paints the whole photo again for each path with a photo. So paths that show the same photo one after the other become a mask, and the photo is painted once.

JPEG files have the settings as comments, and PNG files as texts, like those of the desktop tool.

**Measured on 2026-12-30** with the painting `harbor.rs` of the tests, as a JPEG of 1200 by 630 pixels. It has text, a gradient, a clip, a mask, a photo of 512 by 650 pixels and all blend modes:

| Where | Time | Memory of the plugin |
| --- | --- | --- |
| A trial plugin in Accent 0.30.0-rc.9 | 160 ms | 16 MiB |

The time is from an Apple computer. The plugin had 4.1 MB, and 2.4 MB without this feature. A test in each push checks that the memory stays under 32 MiB, and that the pixels are the same on Linux and in WebAssembly.

**Differences to the graphics card.** `tests/render.rs` compares the pictures of the graphics card with the SVG files of the same paintings, drawn by the same code as `image_file`. It does this for all documented examples and gallery pictures without custom shaders. Tests in `pixels.rs` check that parts and masks change nothing. The differences:

- Half transparent colors are mixed in sRGB, as in a browser, and not as light. This is also so for the blend modes, and for gradients with transparent colors. `docs_gradients`, `docs_paint_trait` and `gallery_anemone` have them, and the test allows more difference there
- The edges of shapes differ by a shade. In the other examples, at most 2 % of the shrunken picture differ visibly
- Colors have 8 bits while painting. Paint with an opacity below about 0.002 changes nothing, and thousands of very faint layers become too weak
- Custom shaders are missing. The path gets its plain color, and `Picture::has_shader` says so

## Open Questions

- Should the preview have a switch that shows the colors of the web? A designer would then see what readers see.
