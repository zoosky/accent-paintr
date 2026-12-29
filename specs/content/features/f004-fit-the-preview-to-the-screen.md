---
title: "Fit the preview to the screen"
uid: 01a2bf4e-235a-72f8-97ec-f39b15776c1e
alias: f004
state: "done"
priority: "medium"
complexity: "medium"
epic: "e002"
date: 2026-12-29
lead: "The window is never larger than the screen."
dependencies: []
acceptance:
  - text: "A painting of 4000 by 5000 opens completely visible"
    done: true
  - text: "Resizing keeps the proportions"
    done: true
  - text: "Paths and shaders look the same as in the export"
    done: true
file_refs: ["src/gpu.rs", "src/lib.rs"]
related: ["f011"]
---

## Overview

The preview shrinks to fit the screen and can be resized. The export keeps its size.

## Motivation

The window has the size of width and height times scale and cannot be resized. Large paintings do not fit.

## Scope

In scope:

- A starting size that fits the screen
- Resizing with the same proportions

Out of scope:

- Zooming into the picture

## Design

Separate the window size from the output size. The preview texture follows the window (with `--keep-paint` it keeps the export size and is scaled). The window can have any shape, and the picture is centered with its own proportions; shaders get the output size, so that they look the same.
