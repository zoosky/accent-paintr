---
title: "Paint image files"
uid: 01a2bf4e-23e4-762d-82c8-4c3502a6fa35
alias: f018
state: "done"
priority: "low"
complexity: "medium"
epic: "e005"
date: 2026-12-29
lead: "Use a photo or drawing in a painting."
dependencies: ["f010"]
acceptance:
  - text: "An image keeps its colors when it is painted and saved"
    done: true
  - text: "The color at a point can be read"
    done: true
file_refs: ["src/picture.rs", "src/shaders/image.wgsl", "src/gpu.rs", "src/svg.rs"]
related: []
---

## Overview

Load an image file, paint it on the canvas, and read its colors.

## Motivation

Shaders can use a texture, but there is no function that loads one from a file.

## Scope

In scope:

- PNG and JPEG
- Painting into a rectangle
- Reading the color at a point

Out of scope:

- Editing images

## Design

Convert from sRGB to linear light when loading. Put the texture into a ready-made shader.

An image replaces the color, like a gradient, so any path can show a part of it. Smaller versions of it are made when it is loaded, so that large photos stay smooth. The orientation from the camera is used, and color profiles are not.
