---
title: "Repaint when the code changes"
uid: 01a2bf4e-23f8-730c-a197-4de3c6bb3cbe
alias: f020
state: "proposed"
priority: "low"
complexity: "high"
epic: "e005"
date: 2026-12-29
lead: "See a change without starting the painting by hand."
dependencies: ["f001"]
acceptance:
  - text: "Saving a file updates the preview without another command"
    done: false
  - text: "The seed stays the same"
    done: false
file_refs: []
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

Start with a documented `cargo watch` or similar command, and check whether that is enough. Loading code into a running program is much more work.

## Open Questions

- Is a documented command good enough?
