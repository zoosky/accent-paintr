---
title: "Gradients"
uid: 01a2bf4e-23d1-70be-8b09-e4ed27a4d3c8
alias: f016
state: "proposed"
priority: "low"
complexity: "medium"
epic: "e005"
date: 2026-12-29
lead: "Fill a path with a gradient without writing GLSL."
dependencies: []
acceptance:
  - text: "A path can be filled with both kinds"
    done: false
  - text: "The gradient looks the same at every scale"
    done: false
file_refs: ["src/canvas.rs", "src/shaders.rs"]
related: ["f012"]
---

## Overview

Linear and radial gradients with several colors.

## Motivation

A gradient now needs a custom shader.

## Scope

In scope:

- Linear and radial gradients
- Color stops with opacity

Out of scope:

- Mesh gradients

## Design

Offer ready-made shaders with a Rust interface. Mix colors in linear light, as the rest of accent-paintr does.
