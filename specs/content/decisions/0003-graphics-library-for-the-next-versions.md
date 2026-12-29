---
title: "Graphics library for the next versions"
uid: 01a2bf4e-2417-7109-9390-3d603c05d669
alias: '0003'
state: "accepted"
date: 2026-12-29
lead: "Move to wgpu."
related: ["f011", "f013", "e004"]
---

<!-- MADR 4: https://github.com/adr/madr/releases/tag/4.0.0
     The `state` field carries the MADR `status`. -->

## Context and Problem Statement

The window and graphics libraries are old, see f011. Apple has deprecated OpenGL on macOS. Should accent-paintr update to current versions, or move to wgpu?

## Decision Drivers

- Existing GLSL shaders of users
- macOS, which has only an old OpenGL version
- The amount of work
- Sliders, which need a user interface library that fits

## Considered Options

1. Update glium, glutin and winit first
2. Move to wgpu now
3. Stay on the current versions

## Decision Outcome

Chosen option: "Move to wgpu now". All libraries of accent-paintr have to be maintained, or their code moves into this repository. The last release of glium is from October 2024, so it does not qualify, while wgpu has a release every few months.

### Consequences

- Good, because it uses Metal on macOS and Vulkan on Linux, which are not deprecated
- Good, because the multisampling code for macOS is no longer needed
- Good, because user interface libraries for the sliders in f013 work with wgpu
- Bad, because nearly all graphics code changes
- Bad, because custom GLSL shaders need a conversion

### Confirmation

Before the change, build a small trial: one path, one custom shader with `#include`, and a headless export on macOS and Ubuntu.

## Pros and Cons of the Options

### Update glium, glutin and winit first

- Good, because the change is smaller
- Bad, because glium itself is developed slowly

### Move to wgpu now

- Good, because it uses Metal and Vulkan
- Bad, because GLSL shaders with `#include` need a conversion
- Bad, because nearly all graphics code changes

### Stay on the current versions

- Good, because it costs nothing now
- Bad, because a system or Rust update can break it at any time
