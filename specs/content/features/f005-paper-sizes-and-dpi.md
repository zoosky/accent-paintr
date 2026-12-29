---
title: "Paper sizes and DPI"
uid: 01a2bf4e-2364-73d7-b678-c5420ad2f542
alias: f005
state: "done"
priority: "high"
complexity: "medium"
epic: "e003"
date: 2026-12-29
lead: "Export for a print size without calculating the scale."
dependencies: []
acceptance:
  - text: "--size A3 --dpi 300 gives 3508 by 4961 pixels for a world with matching proportions"
    done: true
  - text: "A world with other proportions gives a clear message"
    done: true
  - text: "Image programs show the right size in cm"
    done: true
file_refs: ["src/paper.rs", "src/lib.rs", "src/render.rs"]
related: ["f007"]
---

## Overview

Options such as `--size A3 --dpi 300` set the number of pixels.

## Motivation

Printing now means dividing pixels by the resolution of the printer. canvas-sketch has paper sizes and units.

## Scope

In scope:

- A3, A4 and other common sizes, and free sizes in mm, cm and inches
- The resolution in the PNG file

Out of scope:

- Bleed and crop marks

## Design

Work out the scale from the paper size and the size of the world. If the proportions differ, stop with a message that names both.

A paper size does not set the width and height of the world, because that would change the composition. The message names a height that fits.

The paper turns with the painting, and differences of up to 0.2 percent are accepted, so that whole numbers such as 512 by 724 work for A3.
