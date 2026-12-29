---
title: "Repaint when the code changes"
uid: 01a2bf4e-23f8-730c-a197-4de3c6bb3cbe
alias: f020
state: "done"
priority: "low"
complexity: "high"
epic: "e005"
date: 2026-12-29
lead: "See a change without starting the painting by hand."
dependencies: ["f001"]
acceptance:
  - text: "Saving a file updates the preview without another command"
    done: true
  - text: "The seed stays the same"
    done: true
file_refs: ["src/watch.rs", "src/window.rs"]
related: []
---

## Overview

The preview updates after the painting is saved in the editor, with the same seed.

## Motivation

Shaders already reload while the painting runs. A change in Rust code needs a new start. canvas-sketch, vsketch and OPENRNDR reload everything.

## Scope

In scope:

- Building again after a change
- Keeping the seed and the place of the window

Out of scope:

- Keeping the state of a running animation

## Design

`--watch` checks the files that cargo lists next to the program. After a change it runs `cargo build`, and then the program replaces itself with the new one. The seed and the place of the window are passed on.

A documented command such as `cargo watch` was not enough, because it would lose the seed and the place of the window. Windows cannot replace a running program, so it is not supported there.
