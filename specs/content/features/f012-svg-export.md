---
title: "SVG export"
uid: 01a2bf4e-23a8-73f4-9fa3-25ceb4495551
alias: f012
state: "done"
priority: "high"
complexity: "high"
epic: "e005"
date: 2026-12-29
lead: "Save paths as vectors, for plotters and for editing."
dependencies: []
acceptance:
  - text: "The SVG of the examples without custom shaders looks like their PNG"
    done: true
  - text: "Curves stay curves"
    done: true
  - text: "A painting with a custom shader prints a warning"
    done: true
  - text: "Width and height match the world"
    done: true
file_refs: ["src/svg.rs", "src/render.rs"]
related: []
---

## Overview

`--format svg` writes the paths of a frame as an SVG file.

## Motivation

Plotters need vectors. vsketch and whiskers export SVG. The paths are already vectors inside accent-paintr, until they are turned into triangles.

## Scope

In scope:

- Fills and strokes with color, opacity and width
- One file per frame, named like the PNG files

Out of scope:

- Custom shaders, which have no SVG form
- Sorting paths for plotters

## Design

Write the elements of the canvas before they are rasterized. SVG has its origin at the top left, so flip the vertical axis. For a custom shader, use the plain color and print a warning.

The check used `simple` at first, but it paints with a custom shader. `tests/render.rs` now compares all examples without one.

Transparent colors look different, because programs for SVG files mix them in sRGB and accent-paintr in linear light. The guide says so.

With `--keep-paint`, the file has the paths of all frames.

There are no layers for each color. Paths have to stay in the order they were painted, or the picture changes, and sorting is out of scope.
