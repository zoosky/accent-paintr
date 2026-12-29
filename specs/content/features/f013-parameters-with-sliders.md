---
title: "Parameters with sliders"
uid: 01a2bf4e-23b2-774b-8dce-25603ea78654
alias: f013
state: "done"
priority: "medium"
complexity: "high"
epic: "e005"
date: 2026-12-29
lead: "Change values while the painting runs."
dependencies: ["f011"]
acceptance:
  - text: "Moving a slider paints again with the same seed"
    done: true
  - text: "Every parameter can be set on the command line"
    done: true
  - text: "A saved picture can be painted again with its parameters"
    done: true
file_refs: ["src/parameters.rs", "src/panel.rs", "accent-paintr_derive/src/lib.rs"]
related: ["f007", "0003"]
---

## Overview

A painting declares its parameters in a struct. They become sliders in the preview and options on the command line.

## Motivation

Trying out a value now means editing and building again. vsketch, whiskers and OPENRNDR generate controls from code.

## Scope

In scope:

- Numbers, switches and choices
- The same parameters as command line options
- Parameters stored with a saved picture

Out of scope:

- Animating parameters over time

## Design

The derive macro `Parameters` describes the fields of a struct. From that come the options of the command line, the panel in the preview and the text in saved files. After a change, the painting is set up again with the same seed.

The panel is made with egui. Its own painter needs an older version of wgpu than this project, so `src/panel.rs` has a small one. The panel is in the preview window, because a second window would need its own place on the screen.
