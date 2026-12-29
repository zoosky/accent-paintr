---
title: "Rect::extent is wrong for negative coordinates"
uid: 01a2bf4e-22f4-7502-a3fb-e0be31fd0266
alias: b006
state: "open"
priority: "medium"
affects: "All"
epic: "e001"
date: 2026-12-29
lead: "The right and top edges never go below 0, which also makes polygons scale from the wrong point."
file_refs: ["src/forms/rect.rs", "src/forms/polygon.rs"]
related: []
---

## Symptom

The extent of points left of or below the origin is too large. `Polygon::center` and `Polygon::scale` use it and are wrong too.

## Steps to Reproduce

1. Call `Rect::extent` with the points (-10, -10) and (-5, -4).

**Expected:** width 5, height 6.

**Actual:** width 10, height 10.

## Cause

The search for the maximum starts at 0 instead of the lowest number.

## Fix

Start with `f32::MIN`. Decide what an empty list of points returns, and test it.
