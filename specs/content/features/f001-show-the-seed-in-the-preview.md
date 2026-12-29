---
title: "Show the seed in the preview"
uid: 01a2bf4e-233a-715b-bb08-eaff438b4083
alias: f001
state: "proposed"
priority: "high"
complexity: "low"
epic: "e002"
date: 2026-12-29
lead: "Always say which seed is on screen."
dependencies: []
acceptance:
  - text: "The title shows the current seed at the start and after R"
    done: false
  - text: "The seed is printed when it changes"
    done: false
  - text: "Painting again with this seed gives the same picture"
    done: false
  - text: "The guide no longer asks for a workaround"
    done: false
file_refs: ["src/render.rs", "src/gpu.rs"]
related: ["f002", "f003"]
---

## Overview

The window title shows the seed. When R picks a new one, the seed is also printed in the terminal.

## Motivation

R picks a random seed and does not show it. A picture you like cannot be painted again, unless the painting prints the seed itself. This is the largest gap for users.

## Scope

In scope:

- Seed in the window title
- Seed in the terminal after each change

Out of scope:

- An overlay in the picture

## Design

Set the title where a new seed is applied, for example `accent-paintr, seed 7`. The guide tells people to print the seed themselves; replace that text.
