---
title: "Paper sizes and DPI"
uid: 01a2bf4e-2364-73d7-b678-c5420ad2f542
alias: f005
state: "proposed"
priority: "high"
complexity: "medium"
epic: "e003"
date: 2026-12-29
lead: "Export for a print size without calculating the scale."
dependencies: []
acceptance:
  - text: "--size A3 --dpi 300 gives 3508 by 4961 pixels for a world with matching proportions"
    done: false
  - text: "A world with other proportions gives a clear message"
    done: false
  - text: "Image programs show the right size in cm"
    done: false
file_refs: ["src/lib.rs"]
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

## Open Questions

- Should a paper size also set the width and height of the world?
