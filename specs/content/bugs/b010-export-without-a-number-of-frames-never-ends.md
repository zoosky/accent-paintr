---
title: "Export without a number of frames never ends"
uid: 01a2bf4e-231c-711e-9b00-02aac70300ad
alias: b010
state: "open"
priority: "high"
affects: "All"
epic: "e001"
date: 2026-12-29
lead: "--output without --frames writes files until the disk is full or someone stops it."
file_refs: ["src/lib.rs", "src/render.rs"]
related: []
---

## Symptom

A person who only wants to save a picture gets thousands of files.

## Steps to Reproduce

1. Run a painting with `--output out` and without `--frames`.
2. Stop it after 3 seconds and count the files.

**Expected:** one picture, or a message that asks for `--frames`.

**Actual:** 1,372 files at 64 by 64 pixels.

## Cause

Without `--frames` the frame loop has no end. That is right for the preview, but not for files.

## Fix

Save one frame when `--output` is set and `--frames` is not. The guide warns about the endless export; change that text.
