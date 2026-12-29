---
title: "Progress and clear messages for exports"
uid: 01a2bf4e-2382-74ef-a94d-d75c793e62cd
alias: f008
state: "done"
priority: "medium"
complexity: "low"
epic: "e003"
date: 2026-12-29
lead: "Say how far an export is, and what to do when it fails."
dependencies: []
acceptance:
  - text: "--scale 400 names the limit and a scale that works"
    done: true
  - text: "--width 0 names the option that is wrong"
    done: true
  - text: "An export of 100 frames shows its progress"
    done: true
file_refs: ["src/lib.rs", "src/progress.rs"]
related: ["b011"]
---

## Overview

Exports show the number of finished frames. Known errors get a message that helps.

## Motivation

Long exports show nothing. A picture that is too large already names the largest possible size, since f011.

## Scope

In scope:

- Progress in the terminal
- Messages for sizes that are 0 or too large
- The largest possible scale in the message

Out of scope:

- Painting in tiles to go beyond the limit

## Design

Ask the graphics card for its largest texture before painting. Write progress to the error output, and only when it is a terminal, so that scripts are not disturbed.

With `--size`, the message suggests a lower `--dpi` instead of a scale. A single picture shows no progress. `--frames_per_second 0`, which ended in a panic, is now an error too.
