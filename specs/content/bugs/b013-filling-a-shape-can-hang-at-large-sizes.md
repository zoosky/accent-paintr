---
title: "Filling a shape can hang at large sizes"
uid: 01a2bf6e-e9ba-71a1-8c4d-f16a4e63ecac
alias: b013
state: "open"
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

Update lyon_path and lyon_tessellation to the current version, if it fills these shapes. This does not depend on the decision in 0003, because lyon does not use the graphics library.

## Verification

Export the painting above in a test with a time limit.
