---
title: "PNG files with 16 bits per channel"
uid: 01a2bf4e-236f-77a6-b540-c8367128ea9c
alias: f006
state: "proposed"
priority: "medium"
complexity: "medium"
epic: "e003"
date: 2026-12-29
lead: "Smooth gradients for print and further editing."
dependencies: ["b001"]
acceptance:
  - text: "The option saves a PNG with 16 bits per channel"
    done: false
  - text: "The stripes from b001 give 64 different values"
    done: false
  - text: "8 bits stay the default"
    done: false
file_refs: ["src/render.rs"]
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

b001 already reads floats from the graphics card. Round them to 16 bits instead of 8. The current version of `image` may need the update in f010 for this.
