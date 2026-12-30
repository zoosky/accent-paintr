---
title: "Split the core from the window and the graphics card"
uid: 01a2c308-b470-70a7-80cd-f51149169f00
alias: f021
state: "done"
priority: "high"
complexity: "high"
epic: "e006"
date: 2026-12-29
lead: "A crate that only needs Rust, for paintings in other programs."
dependencies: []
acceptance:
  - text: "The core crate builds for `wasm32-wasip1`, and each push checks it"
    done: true
  - text: "The core does not depend on wgpu, winit, egui or clap"
    done: true
  - text: "The examples run without changes, or the notes of the version say what to change"
    done: true
  - text: "The pictures of the gallery do not change"
    done: true
  - text: "A painting without custom shaders works in both crates"
    done: true
file_refs: ["accent-paintr-core/src/lib.rs", "accent-paintr-core/src/element.rs", "accent-paintr-core/src/frame.rs", "src/gpu.rs", "src/brushes.rs", "src/lib.rs"]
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

Four places tied the core to the graphics card:

- `Canvas` held a `Shader`. In the core, an element has an optional `CustomShader`. Only the desktop tool can read what is in it
- `Element`, `Brush` and `Clip` were in `gpu.rs`. They are in the core now
- `Image::load` took a `Gpu` to check the largest size and to keep the texture. The core only reads the pixels. The desktop tool makes the texture when it paints the image for the first time, and the image keeps it for this run
- `Svg::add` took a `Gpu` to warn about custom shaders. The mark of the element is enough

`rayon` is a normal dependency of the core. In the sandbox it has no threads, and uses the current one. The tests of the core run there in each push, with a painting that uses `into_par_iter`.

The derives write `accent_paintr` as the name of the crate. A program that only uses the core gives it this name in its `Cargo.toml`. Then the same file of a painting works with both crates.

The core has no clap. `World` was also a part of the command line, so the desktop tool has its own `WorldOptions` for that. The core knows the name, limits and help of a parameter and reads its value from a text, and the desktop tool makes the options from that.

All pictures of the examples had the same bytes before and after the split, as PNG and as SVG, apart from the version in them.
