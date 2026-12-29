---
title: "Paint carries over between frames and seeds"
uid: 01a2bf4e-22df-76c2-ba9e-c21cc2e50bfc
alias: b004
state: "done"
priority: "high"
affects: "All"
epic: "e001"
date: 2026-12-29
lead: "The picture is not cleared, although the guide says that each frame starts empty."
file_refs: ["src/render.rs", "docs/content/posts/01.being-the-illustrator/default.md"]
related: ["0002"]
---

## Symptom

Without a background, each frame is painted on top of the one before. With `--brainstorm`, pictures of different seeds mix.

## Steps to Reproduce

1. Fill the canvas with white at an opacity of 0.5, and paint no background.
2. Run with `--brainstorm --frames 4 --output out`.
3. Read the same pixel in the four files.

**Expected:** the same value in all four files.

**Actual:** 188, 224, 240 and 248.

## Cause

The texture that frames are painted on is created once per run and never cleared.

## Fix

Decide first between clearing and keeping, see 0002. In any case, clear when the seed changes, and make the guide say what happens.
