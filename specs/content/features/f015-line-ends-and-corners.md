---
title: "Line ends and corners"
uid: 01a2bf4e-23c6-70a3-8ccf-1b8e741c571b
alias: f015
state: "proposed"
priority: "medium"
complexity: "low"
epic: "e005"
date: 2026-12-29
lead: "Choose round, square or flat line ends and corners."
dependencies: []
acceptance:
  - text: "All ends and corners can be set"
    done: false
  - text: "Existing paintings do not change"
    done: false
  - text: "The guide shows the options"
    done: false
file_refs: ["src/canvas.rs", "src/raster.rs"]
related: []
---

## Overview

Add settings for the ends and corners of lines to the canvas.

## Motivation

The corner style is fixed in the code and there is no setting for ends. Round lines have to be built from circles.

## Scope

In scope:

- Butt, round and square ends
- Miter, round and bevel corners

Out of scope:

- Dashed lines
- Lines that change their width

## Design

lyon has these settings. Store them in the canvas like the stroke width, and keep the current look as the default.
