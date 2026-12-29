---
title: "Keys for seeds, pause and restart"
uid: 01a2bf4e-2350-7118-8463-c3316088200e
alias: f003
state: "in_progress"
priority: "medium"
complexity: "low"
epic: "e002"
date: 2026-12-29
lead: "Step through seeds, stop the animation, and start again."
dependencies: ["f001"]
acceptance:
  - text: "All keys work on macOS and Linux"
    done: false
  - text: "Previous seed after R returns to the picture before"
    done: true
  - text: "The guide lists every key"
    done: true
file_refs: ["src/render.rs"]
related: []
---

## Overview

Arrow keys go to the previous and next seed, the space bar pauses, and one key starts the current seed again.

## Motivation

R jumps to a random seed and there is no way back.

## Scope

In scope:

- Previous and next seed
- Pause and continue
- Restart with the same seed
- A list of the keys in the guide and in the terminal at the start

Out of scope:

- Keys that a person can configure

## Design

Extend the match on keys in `render_frame`. Keep the last seeds, so that the way back also works after R.

The keys were pressed by a script on Linux. On macOS, a person tried them: all work, but Enter had no visible effect, because that painting stands still. The terminal now says that the painting started again. Enter has to be tried once more.
