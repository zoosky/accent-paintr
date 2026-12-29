---
title: "Bad input ends the program with a panic"
uid: 01a2bf4e-2326-767c-813f-2310763cd963
alias: b011
state: "open"
priority: "medium"
affects: "All"
epic: "e001"
date: 2026-12-29
lead: "An invalid number in a path or a folder that cannot be created gives a crash instead of an error message."
file_refs: ["src/raster.rs", "src/lib.rs"]
related: ["f008", "f009"]
---

## Symptom

The program stops with a panic and a source line of accent-paintr. It does not say which path is wrong.

## Steps to Reproduce

1. Fill a path with a point that contains `f32::NAN`.
2. Or export to a folder that cannot be created, such as `--output /dev/null/x`.

**Expected:** an error message from `run_fn`, and for paths a hint about the number.

**Actual:** `Tessellation failed: UnsupportedParamater`, or `could not create /dev/null/x`, both as a panic.

## Cause

`raster_path` and `run_fn` panic, although both return a `Result`.

## Fix

Return errors in all three places: fill, stroke and the output folder. Test that `run_fn` returns an error.
