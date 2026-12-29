---
title: "Filling a shape can hang at large sizes"
uid: 01a2bf6e-e9ba-71a1-8c4d-f16a4e63ecac
alias: b013
state: "done"
priority: "critical"
affects: "Files and preview"
epic: "e001"
date: 2026-12-29
lead: "Some paintings never finish at print size."
file_refs: ["src/raster.rs", "Cargo.toml"]
related: ["f015"]
---

## Symptom

The program uses one processor core completely and never paints the first frame. There is no message.

## Steps to Reproduce

1. Run `cargo run --release --example gallery_strata -- --width 4000 --height 5000 --frames 1 --output out`.
2. Wait. The same command with `--seed 3`, or with a width of 2000 and a height of 2500, takes a second.

**Expected:** a picture after about a second.

**Actual:** the program does not end. It was stopped after 50 seconds.

## Root Cause

Filling a path never returns from `EventQueue::insert_sorted` in lyon_tessellation 0.15. It depends on the exact coordinates, so any painting can be affected.

## Fix

lyon_path and lyon_tessellation are updated from 0.15 to 1.0, and euclid, which they share with the crate, from 0.20 to 0.22. This does not depend on the decision in d003, because lyon does not use the graphics library.

The new version treats some paths differently, so the crate keeps the old look: sharp corners of lines are cut off, lines that turn back keep their width, and a path without `move_to` starts at the origin. Two small differences remain. Corners between about 29 and 41 degrees are pointed instead of cut off, and very sharp corners between short lines end flat at the corner.

## Verification

The shape was reduced to four points that still hang in the old version. A unit test in `src/raster.rs` fills them with a time limit. The painting above takes about a second.
