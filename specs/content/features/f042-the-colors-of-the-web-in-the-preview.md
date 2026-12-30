---
title: "The colors of the web in the preview"
uid: 01a2c810-b251-735d-b825-ed9c6f6d5f7b
alias: f042
state: "done"
priority: "medium"
complexity: "medium"
epic: "e006"
date: 2026-12-30
lead: "One key shows a painting as readers of a web page see it."
dependencies: ["f023"]
acceptance:
  - text: "W switches the colors and back, also while the preview is paused"
    done: true
  - text: "The window shows the same colors as a JPEG file of the core"
    done: true
  - text: "The switch stays on for the next seed, and after a change of the code with --watch"
    done: true
  - text: "Saved files do not change"
    done: true
  - text: "The guide and the terminal list the key"
    done: true
file_refs: ["src/render.rs", "src/preview.rs", "accent-paintr-core/src/pixels.rs"]
related: ["f003", "f022", "f023"]
---

## Overview

The key W in the preview switches between the colors of the graphics card and those of a web page.

## Motivation

The desktop tool mixes half transparent colors as light. Browsers mix them in sRGB, and so do the SVG and JPEG pictures of the core. A person who designs a picture for an article saw other colors than its readers.

## Scope

In scope:

- The key, for the window only
- The title of the window always says "print colors" or "web colors". The first texts in the terminal named a "saved PNG file", which sounded as if W had saved one

Out of scope:

- Saving PNG files with the colors of the web. `Picture::image_file` does that, and `--format svg`
- `--keep-paint`. The canvas has only the paint of the last frame, so the terminal says that it does not work

## Design

The preview starts with print colors, or with web colors for `--format svg`, because then S saves a file that looks like that. With `--keep-paint` it always has print colors.

After W, the core paints the canvas with the code of `image_file`, in the size of the window, and the window shows these pixels. A second way to mix colors on the graphics card would be faster, but could differ from what readers get. So the window also shows the other limits of web pictures: custom shaders are missing, with a warning in the terminal, and very faint layers are weaker.

As in a JPEG file, there is white where nothing is painted. If the core cannot paint a picture, the preview goes back to the graphics card and says why.

## Tests

A script pressed the keys on Linux: W while painting and while paused, then the next seed, another size of the window, Enter and S. The window had exactly the colors of the core, and the saved PNG file those of `--output`. On macOS, a person has not pressed the key yet. There, previews were opened with the state that `--watch` keeps, with the switch on and off.

At 1024 by 1300 pixels, a frame of five gallery paintings took between 2 and 260 ms on an Apple computer, so paintings with many thousand paths do not move smoothly.
