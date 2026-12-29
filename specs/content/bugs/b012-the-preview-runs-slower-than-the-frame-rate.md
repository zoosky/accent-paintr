---
title: "The preview runs slower than the frame rate"
uid: 01a2bf4e-2330-75d1-b651-b794788f9552
alias: b012
state: "open"
priority: "medium"
affects: "Preview only"
epic: "e001"
date: 2026-12-29
lead: "The preview waits a full frame after painting, whatever the painting took."
file_refs: ["src/render.rs"]
related: []
---

## Symptom

Animations run slower in the preview than in the exported video. Found by reading the code; not measured yet.

## Steps to Reproduce

1. Preview a painting that needs 20 milliseconds per frame, with `--frames_per_second 24`.
2. Measure the time for 240 frames.

**Expected:** about 10 seconds.

**Actual:** about 15 seconds, going by the code.

## Cause

`render_frames` sleeps for the length of a frame after each frame and does not subtract the time for painting.

## Fix

Sleep only for what is left of the frame. Measure before and after the fix.
