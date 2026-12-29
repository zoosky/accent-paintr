---
title: "A core without a graphics card"
uid: 01a2c308-9b43-7638-80d9-d3d6e5d7b6fd
alias: e006
state: "proposed"
date: 2026-12-29
lead: "Paint where there is no window and no graphics card, such as in a plugin of Accent CMS."
related: ["f021", "f022", "f023", "e007", "e008"]
---

## Overview

Split accent-paintr into a core that only needs Rust, and the desktop tool with the window, the shaders and the sliders. The core writes SVG and JPEG pictures by itself.

This epic takes over phases 1 and 2 of E054 in the Accent repository. That epic describes the code of 2020, so a large part of it is done already:

| E054 | Today |
| --- | --- |
| Phase 0: checks for each change, rules for agents | Done, except for the row in the rules of Accent |
| Phase 1: a core without a graphics card | Open, see f021. The library now uses wgpu instead of OpenGL |
| Phase 2: SVG output | Mostly done with f012. Open for web pages, see f022 |
| Phase 5: pictures made of pixels | Open. More important than in E054, see f023 |
| "The code is of 2020" | Solved with e004 |

## Problem

- The library does not build for `wasm32-wasip1`, the system of the plugins. The build stops in `winit`, the window library.
- `Canvas` holds a `Shader`, `Image::load` needs a `Gpu`, and `Element` is in `gpu.rs`. So even a painting that only uses paths needs a graphics card.
- SVG files are made for a printer or an editor, not for a web page with several pictures.

## Target

- A painting without custom shaders works in the desktop tool and in the core without changes.
- The core builds for `wasm32-wasip1`, and each push checks that.
- The desktop tool paints as before.

## Risks

- The split changes public types. Do it in one version, with a note on what to change.
- Pictures of the core and of the graphics card can differ slightly, see f023.
