---
title: "Looks for photos"
uid: 01a2c308-b4eb-701c-80e5-812f5b12aeaf
alias: f027
state: "done"
priority: "medium"
complexity: "medium"
epic: "e007"
date: 2026-12-29
lead: "Give different photos one style, for example with two colors."
dependencies: ["f021"]
acceptance:
  - text: "Duotone, tint, gray and shade work, each with a strength"
    done: true
  - text: "Each look is the same as an SVG filter and in pixels, within 2 of 255 steps"
    done: true
  - text: "A look works on a photo that is only linked"
    done: true
  - text: "Three very different photos look like one series with the same look"
    done: true
file_refs: ["accent-paintr-core/src/look.rs", "accent-paintr-core/src/picture.rs", "accent-paintr-core/src/svg.rs", "examples/docs_looks.rs"]
related: ["f018", "f022"]
---

## Overview

Change the colors of a photo before anything is painted on it. Duotone maps dark parts to one color and bright parts to another one.

## Motivation

Photos in articles come from different cameras and people. With one look for all, a site has a style, even if the photos do not match. It is also what makes a photo and the art on top belong together.

## Scope

In scope:

- Duotone, tint, gray and shade
- Colors that are taken from the photo, for the art and the letters

Out of scope:

- Changes to a part of the photo

## Design

Accent keeps the SVG filters `feColorMatrix` and `feComponentTransfer`. So a look also works in f031, where the plugin never sees the photo. SVG filters calculate in linear light if nothing else is set. Set `color-interpolation-filters` to `sRGB`, and use the same math for pixels.

As built:

- Each look is a matrix that multiplies the sRGB values, also with a strength. Two looks become one matrix. For this reason, one `feColorMatrix` is sufficient, and `feComponentTransfer` is not necessary
- The new values are always from 0 to 1. A look that increases the contrast would need limits, and is not included
- Tests compare the filter with the pixels for PNG and JPEG files. Chrome and `resvg` show a difference of 1 of 255 steps. Accent keeps the filter in a page. Safari and Firefox were not tested
- An SVG contains the original photo one time, whatever number of looks it has. If a picture file shows the photo much smaller, the look is in the pixels
- `Image::colors` counts groups of similar colors with whole numbers. It gives the same colors on each computer
- Three photos were compared: a sunset at sea, a table with Christmas decoration, and a tree at a lake on a gray day. The duotone makes them a series. Tint and a low strength keep more of the differences
