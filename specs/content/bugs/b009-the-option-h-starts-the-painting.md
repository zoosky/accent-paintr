---
title: "The option -h starts the painting"
uid: 01a2bf4e-2312-73fc-8235-353ddaa2233b
alias: b009
state: "open"
priority: "medium"
affects: "All"
epic: "e001"
date: 2026-12-29
lead: "The usual option for help is taken by the height."
file_refs: ["src/lib.rs"]
related: ["f009"]
---

## Symptom

`-h` without a value shows neither help nor an error. The painting starts.

## Steps to Reproduce

1. Run a painting with `-- -h`.

**Expected:** the help text.

**Actual:** the painting runs until it is stopped.

## Cause

`--height` uses `h` as its short form. `--help` works.

## Fix

Give `-h` back to the help and remove the short form of `--height`. This breaks scripts that use `-h 1000`, so mention it in the release notes. Update the help text in the guide.
