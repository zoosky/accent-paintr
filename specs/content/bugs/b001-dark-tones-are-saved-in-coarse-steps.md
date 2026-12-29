---
title: "Dark tones are saved in coarse steps"
uid: 01a2bf4e-22c1-74ed-a295-8645bfaea300
alias: b001
state: "done"
priority: "high"
affects: "All"
epic: "e001"
date: 2026-12-29
lead: "Colors are cut to 8 bits before the sRGB conversion, which causes bands in dark areas."
file_refs: ["src/render.rs", "src/gpu.rs"]
related: ["b002", "f006"]
---

## Symptom

Dark gradients show visible bands in saved PNG files.

## Steps to Reproduce

1. Paint 64 stripes with linear light from 0 to 2 percent.
2. Save the picture with `--frames 1 --output out`.
3. Count the different gray values.

**Expected:** about 38 different gray values, 0 to 38.

**Actual:** 6 values: 0, 13, 22, 28, 34 and 38.

## Cause

`Gpu::read_to_ram` reads the texture as `u8`. `render_frame` converts these 8-bit linear values to sRGB afterwards, when the detail is already lost. The texture itself holds 32-bit floats.

## Fix

Read the texture as floats, convert to sRGB, and round to 8 bits last. Test with the stripes above. Compare the gallery pictures, and paint them again if they change visibly.
