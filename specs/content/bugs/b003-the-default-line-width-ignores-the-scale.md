---
title: "The default line width ignores the scale"
uid: 01a2bf4e-22d5-704d-9f2f-8ea892e6676e
alias: b003
state: "done"
priority: "high"
affects: "All"
epic: "e001"
date: 2026-12-29
lead: "Lines without a set width get thinner compared to the picture when it is exported larger."
file_refs: ["src/canvas.rs"]
related: []
---

## Symptom

An export at a larger scale differs from the preview: lines with the default width look much thinner.

## Steps to Reproduce

1. Stroke a line without calling `set_stroke_width`.
2. Save it with `--scale 1` and with `--scale 8`.
3. Measure the height of the line in pixels.

**Expected:** the line at scale 8 is 8 times as high.

**Actual:** it is 2 pixels high in both files.

## Cause

`Canvas::new` sets `stroke_width` to 1, while `set_stroke_width` multiplies by the scale.

## Fix

Start with the scale as the stroke width. Test at two scales.
