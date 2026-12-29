---
title: "Clipping and blend modes"
uid: 01a2bf4e-23da-7180-a86d-f0b7e8209df3
alias: f017
state: "proposed"
priority: "low"
complexity: "high"
epic: "e005"
date: 2026-12-29
lead: "Paint inside a shape, and mix colors in other ways."
dependencies: []
acceptance:
  - text: "Paint outside the clip path does not appear"
    done: false
  - text: "Each blend mode has a test with known colors"
    done: false
  - text: "Edges of the clip path are smooth"
    done: false
file_refs: ["src/gpu.rs", "src/canvas.rs"]
related: []
---

## Overview

Limit painting to a path, and choose how new paint mixes with the paint below.

## Motivation

Only normal blending exists, and nothing can be cut off at a shape.

## Scope

In scope:

- Clipping to a path
- Multiply, screen and add

Out of scope:

- Layers with their own opacity

## Design

Use the stencil buffer for clipping. Multiply, screen and add work with the blending of the graphics card. Both split the drawing into more steps.
