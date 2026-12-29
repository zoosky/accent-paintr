---
title: "Move to current window and graphics libraries"
uid: 01a2bf4e-239f-719f-9fe2-fe3420421b5a
alias: f011
state: "proposed"
priority: "medium"
complexity: "high"
epic: "e004"
date: 2026-12-29
lead: "Maintained versions of winit and OpenGL, or a new graphics library."
dependencies: ["0003"]
acceptance:
  - text: "All 19 paintings of the rendering test pass on macOS and Ubuntu"
    done: false
  - text: "cargo report future-incompatibilities lists nothing"
    done: false
  - text: "Custom shaders of the guide work"
    done: false
file_refs: ["src/gpu.rs", "src/render.rs", "src/multisample.rs"]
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

0003 decides between current versions of the same libraries and wgpu.
