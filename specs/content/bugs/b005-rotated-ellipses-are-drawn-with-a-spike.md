---
title: "Rotated ellipses are drawn with a spike"
uid: 01a2bf4e-22ea-70a5-b95f-5dc2aa6be1b1
alias: b005
state: "done"
priority: "medium"
affects: "All"
epic: "e001"
date: 2026-12-29
lead: "The outline of an ellipse with a phase starts at a point that is not on it."
file_refs: ["src/forms/ellipse.rs"]
related: []
---

## Symptom

A stroked ellipse with two different radii and a phase has a spike and a thick spot.

## Steps to Reproduce

1. Stroke `Ellipse::new(center, V2::new(28., 10.)).with_phase(Angle::degrees(60.))`.
2. Look at the right side of the outline.

**Expected:** an even outline.

**Actual:** a spike where the outline starts and ends.

## Cause

`paint` moves to `circumpoint(phase)`, which treats the phase as an angle on an ellipse that is not rotated. `arc` uses the same phase as the rotation of the ellipse, so it starts somewhere else.

## Fix

Start at the center plus the first radius, rotated by the phase. Check that circles do not change. `circumpoint` has the same problem for rotated ellipses; correct or document it.
