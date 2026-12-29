---
title: "Transparent pixels are saved with wrong colors"
uid: 01a2bf4e-22cb-73c5-833f-50dc4e0f5e32
alias: b002
state: "open"
priority: "high"
affects: "All"
epic: "e001"
date: 2026-12-29
lead: "Half transparent white is saved as gray with too much opacity."
file_refs: ["src/render.rs", "src/gpu.rs"]
related: ["b001"]
---

## Symptom

A picture without a full background has wrong colors and opacity when it is placed on something else.

## Steps to Reproduce

1. Fill the empty canvas once with white at an opacity of 0.5, using `set_color_alpha`.
2. Save the picture and read one pixel.

**Expected:** red, green and blue 255, alpha 128.

**Actual:** all four channels are 188.

## Cause

Two mistakes add up. The sRGB conversion is applied to the alpha channel too. The blended color is also already multiplied by its opacity, and PNG expects it without that.

## Fix

Divide the color by its alpha before the conversion, and leave alpha linear. Opaque pictures do not change.
