---
title: "Graphics library for the next versions"
uid: 01a2bf4e-2417-7109-9390-3d603c05d669
alias: '0003'
state: "proposed"
date: 2026-12-29
lead: "Update glium and winit, or move to wgpu."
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

Proposed option: "Update glium, glutin and winit first", because it removes the old versions with less risk, and keeps custom shaders as they are. A move to wgpu can follow on its own. This is a recommendation; the decision is still open.

### Consequences

- Good, because shaders and pictures should stay the same
- Good, because the update can be checked with the existing rendering test
- Bad, because OpenGL on macOS remains a risk
- Bad, because part of the work is lost if wgpu follows

### Confirmation

Before the decision, build a small trial with each option: one path, one custom shader, and a headless export on macOS and Ubuntu.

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
