---
title: "Move to current window and graphics libraries"
uid: 01a2bf4e-239f-719f-9fe2-fe3420421b5a
alias: f011
state: "done"
priority: "medium"
complexity: "high"
epic: "e004"
date: 2026-12-29
lead: "Maintained versions of winit and OpenGL, or a new graphics library."
dependencies: ["d003"]
acceptance:
  - text: "All 19 paintings of the rendering test pass on macOS and Ubuntu"
    done: true
  - text: "cargo report future-incompatibilities lists nothing"
    done: true
  - text: "Custom shaders of the guide work"
    done: true
file_refs: ["src/gpu.rs", "src/glsl.rs", "src/window.rs", "src/render.rs"]
related: ["f004"]
---

## Overview

Replace winit 0.27, glutin 0.29 and glium 0.32.

## Motivation

New versions of macOS and Linux may stop working with the old libraries. `block` will be rejected by a future Rust version.

## Scope

In scope:

- Window, keys and headless export
- Multisampling on macOS
- Custom shaders

Out of scope:

- New drawing features

## Design

d003 decides between current versions of the same libraries and wgpu. The choice was wgpu, with winit 0.30 for the window.

- Exports need no window and no display.
- `src/glsl.rs` loads shaders with `#include`, in place of `glslwatch`. It adapts their GLSL from OpenGL to wgpu, so the shaders of paintings stay as they are.
- Graphics cards paint 4 samples per pixel at once, and the old version got no more on macOS and in the tests on Linux. Now files are painted in 4 passes, shifted by less than a pixel, and have 16 samples. The preview has 2 passes and 8 samples. With `--keep-paint`, very large pictures have fewer passes, because each needs its own memory.
- Without its default features, winit does not draw a title on Linux desktops where windows have to draw it themselves, such as GNOME with Wayland. The library for it is not maintained. The seed is still in the terminal.

What paintings can no longer do:

- Use textures as uniforms. There was no documented way to create them.
- Use the type `Program`, and values of `glium` as uniforms. `UniformValue` now belongs to accent-paintr.
