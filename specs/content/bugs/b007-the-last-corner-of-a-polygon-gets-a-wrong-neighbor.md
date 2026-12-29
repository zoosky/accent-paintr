---
title: "The last corner of a polygon gets a wrong neighbor"
uid: 01a2bf4e-22fe-75c0-9366-bc4e61f4f893
alias: b007
state: "done"
priority: "low"
affects: "All"
epic: "e001"
date: 2026-12-29
lead: "vertices_with_neighbors returns the corner itself instead of the first corner."
file_refs: ["src/forms/polygon.rs"]
related: []
---

## Symptom

The right neighbor of the last corner is wrong.

## Steps to Reproduce

1. Create a polygon with the corners (0, 0), (1, 0) and (2, 2).
2. Take the last item of `vertices_with_neighbors`.

**Expected:** (1, 0), (2, 2), (0, 0).

**Actual:** (1, 0), (2, 2), (2, 2).

## Cause

The function adds the last corner at both ends of the list. The end needs the first corner.

## Fix

Add the first corner at the end. Test all corners of a triangle.
