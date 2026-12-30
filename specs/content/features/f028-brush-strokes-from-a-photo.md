---
title: "Brush strokes from a photo"
uid: 01a2c308-b501-70ac-ac6c-61d2ed566572
alias: f028
state: "done"
priority: "medium"
complexity: "medium"
epic: "e007"
date: 2026-12-29
lead: "Paint a photo again with strokes that follow its shapes."
dependencies: ["f021", "f023"]
acceptance:
  - text: "Large strokes come first and small ones follow where the photo has details"
    done: true
  - text: "Strokes follow the edges in the photo"
    done: true
  - text: "The number of strokes has a limit, and a picture stays within it"
    done: true
  - text: "The seed changes the strokes, but the photo can still be recognized"
    done: true
  - text: "Settings go from nearly a photo to only a few large strokes"
    done: true
file_refs: ["accent-paintr-core/src/strokes.rs"]
related: ["f018"]
---

## Overview

Strokes in the colors of the photo, in three sizes, that follow its edges.

## Motivation

This is where accent-paintr differs from other tools for covers, which only put text on photos. The photo becomes a painting, and each seed gives another one. It also helps with photos of low quality, whose mistakes disappear.

## Scope

In scope:

- Strokes, dots and lines as ways to paint
- An area around the title with fewer and larger strokes, so that it stays calm

Out of scope:

- Styles that copy a certain artist

## Design

The test painted three layers with strokes of 26, 12 and 5 pixels. The angle comes from the change of brightness between neighboring pixels. Finer strokes were left out where the photo is calm. That took 16 ms for the strokes, and the title stayed readable.

It also showed two mistakes to avoid: single dark strokes in the sky, where the photo has small dark things such as birds, and strokes across edges, because the angle was measured at one place only. Take the average of a small area for both.

As SVG, the strokes had 420 kB, or 90 kB compressed. So this style is made for JPEG, see f023.

`PlacedImage::strokes` returns the strokes, which a painting paints like a shape. Dots and lines leave gaps, so large strokes come first there too.

The space of a title has only large strokes. Small strokes do not go into it. Test with 57 photos of the owner in three formats, with strokes, dots and lines: the lowest measured contrast in 513 pictures was 5.0.

Large strokes that touch this space take their color only from the photo inside of it. More detail adds small strokes gradually, and the most important ones come first.
