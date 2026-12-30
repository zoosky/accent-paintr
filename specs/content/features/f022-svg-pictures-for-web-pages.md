---
title: "SVG pictures for web pages"
uid: 01a2c308-b48b-74eb-bc2b-d5f75823ff5b
alias: f022
state: "done"
priority: "high"
complexity: "medium"
epic: "e006"
date: 2026-12-29
lead: "Return an SVG as a text that can be placed inside of a page."
dependencies: ["f021"]
acceptance:
  - text: "A program gets the SVG as a text, without a file"
    done: true
  - text: "Two pictures in one page do not share an id"
    done: true
  - text: "The same painting and seed give the same bytes, also on another system"
    done: true
  - text: "A picture above the size limit gives an error that says how large it is"
    done: true
  - text: "Nothing in the SVG is removed by the filter of Accent"
    done: true
file_refs: ["accent-paintr-core/src/svg.rs", "accent-paintr-core/src/frame.rs", "accent-paintr-core/tests/core.rs"]
related: ["f012"]
---

## Overview

A function that paints one frame and returns an SVG for a web page.

## Motivation

`Svg` writes files for print. Inside of a page, three things go wrong:

- The names `gradient-1`, `clip-1`, `image-1` and `place-1` are the same in each picture. With two pictures in a page, the second one uses the gradients of the first
- A file can have up to 1 GB
- Numbers have up to 6 digits, which nobody sees on a screen

## Scope

In scope:

- A prefix for all ids, from the caller. Accent gives one to each picture as `diagram-id`
- A size limit, 200 kB if nothing else is set
- Fewer digits, set by the size of the picture on the screen
- Images as a link instead of their content, see f031
- A title and a description for screen readers

Out of scope:

- Text as letters instead of paths. The fonts would differ between computers

## Design

`Picture::paint` paints a frame, and `Picture::svg` returns it as a text. `SvgOptions` has the prefix for ids, the width on the screen, the limit, a title and a description.

- **Precision.** Points are off by at most a twentieth of a pixel, at the width that the picture has on the screen. A picture of 300 by 200 pixels with a photo, a word and waves has 6 kB
- **Limit.** Above it, the picture is still counted to the end, but not kept in memory. So the error can say the real size
- **Photos.** `Image::with_link` adds the address to an image that was read. `Image::linked` has only an address and a size, for photos that a plugin cannot read, see f031
- **Shaders.** `Picture::has_shader` says if a path gets its plain color instead

**The same bytes.** `accent-paintr-core/tests/shared/harbor.svg` was made on macOS. Each push paints it again on Linux and in WebAssembly, and compares all bytes. A painting that calculates with `sin` or `powf` by itself can still differ in a last digit between two systems, because Rust takes these functions from the system. In a plugin they are a part of the plugin, so they are the same everywhere.

**The filter of Accent.** Accent 0.30.0-rc.9 built a page with two pictures from a trial plugin, with gradients, a clip, a mask, a linked photo, all blend modes, a title and a description. All bytes were the same as before the filter. A copy of a few rules of the filter in the tests would not be enough, because they can change. The check in f030 with the real Accent repeats this for each push.
