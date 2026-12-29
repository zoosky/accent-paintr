---
title: "Parameters with sliders"
uid: 01a2bf4e-23b2-774b-8dce-25603ea78654
alias: f013
state: "proposed"
priority: "medium"
complexity: "high"
epic: "e005"
date: 2026-12-29
lead: "Change values while the painting runs."
dependencies: ["f011"]
acceptance:
  - text: "Moving a slider paints again with the same seed"
    done: false
  - text: "Every parameter can be set on the command line"
    done: false
  - text: "A saved picture can be painted again with its parameters"
    done: false
file_refs: []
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

A derive macro similar to `UniformSet`. The controls need a user interface library, such as egui, that fits the choice in 0003.

## Open Questions

- Are the controls in the preview or in a second window?
