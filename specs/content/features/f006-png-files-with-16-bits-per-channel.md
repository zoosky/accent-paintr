---
title: "PNG files with 16 bits per channel"
uid: 01a2bf4e-236f-77a6-b540-c8367128ea9c
alias: f006
state: "done"
priority: "medium"
complexity: "medium"
epic: "e003"
date: 2026-12-29
lead: "Smooth gradients for print and further editing."
dependencies: ["b001"]
acceptance:
  - text: "The option saves a PNG with 16 bits per channel"
    done: true
  - text: "The stripes from b001 give 64 different values"
    done: true
  - text: "8 bits stay the default"
    done: true
file_refs: ["src/render.rs", "src/lib.rs"]
related: ["f010"]
---

## Overview

An option saves PNG files with 16 bits per color channel.

## Motivation

The painting is calculated with 32-bit floats, but only 8 bits are saved.

## Scope

In scope:

- 16-bit PNG as an option

Out of scope:

- EXR and TIFF
- Color profiles other than sRGB

## Design

b001 already reads floats from the graphics card. `--bits 16` rounds them to 16 bits instead of 8. The `png` crate from f005 writes the file, so this does not depend on f010.
