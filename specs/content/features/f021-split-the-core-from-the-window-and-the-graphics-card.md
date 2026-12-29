---
title: "Split the core from the window and the graphics card"
uid: 01a2c308-b470-70a7-80cd-f51149169f00
alias: f021
state: "proposed"
priority: "high"
complexity: "high"
epic: "e006"
date: 2026-12-29
lead: "A crate that only needs Rust, for paintings in other programs."
dependencies: []
acceptance:
  - text: "The core crate builds for `wasm32-wasip1`, and each push checks it"
    done: false
  - text: "The core does not depend on wgpu, winit, egui or clap"
    done: false
  - text: "The examples run without changes, or the notes of the version say what to change"
    done: false
  - text: "The pictures of the gallery do not change"
    done: false
  - text: "A painting without custom shaders works in both crates"
    done: false
file_refs: ["src/canvas.rs", "src/gpu.rs", "src/picture.rs", "src/render.rs", "src/lib.rs"]
related: ["e004", "f011"]
---

## Overview

Move everything that describes a picture into a crate `accent-paintr-core`. The crate `accent-paintr` keeps the window, the graphics card, the shaders, the sliders and the command line, and exports the core, so paintings still need only one `use`.

## Motivation

A plugin has no window and no graphics card. The build for plugins stops in `winit` today.

## Scope

In scope:

- The core: canvas, shapes, transforms, paths, gradients, text, images, noise, seeds, parameters and SVG
- `Element` without types of the graphics card
- Images that load without a `Gpu`

Out of scope:

- New drawing options

## Design

Four places tie the core to the graphics card:

- `Canvas` holds a `Shader`. In the core, an element has an optional mark for a shader, and only the desktop tool knows what it means
- `Element`, `Brush` and `Clip` are in `gpu.rs`. They move to the core
- `Image::load` takes a `Gpu` to check the largest size and to keep the texture. The core only reads the pixels, and the desktop tool makes the texture when it paints
- `Svg::add` takes a `Gpu` to warn about custom shaders. The mark of the element is enough

`rayon` has no threads in the sandbox. Make it optional in the core, and use normal loops without it. Test this first, because the prelude exports it, and paintings use it.

## Open Questions

- Do the parameters of f013 need clap in the core? The description of a parameter does not, only the command line does.
