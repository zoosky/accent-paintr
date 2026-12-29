---
title: "Settings in the PNG file"
uid: 01a2bf4e-2378-718d-9334-864203660097
alias: f007
state: "proposed"
priority: "medium"
complexity: "low"
epic: "e003"
date: 2026-12-29
lead: "A picture knows how it was made."
dependencies: []
acceptance:
  - text: "A PNG reader shows seed, frame, size, scale and version"
    done: false
  - text: "The file contains no personal data"
    done: false
  - text: "Painting with these settings gives the same picture"
    done: false
file_refs: ["src/render.rs"]
related: ["f005", "f010"]
---

## Overview

Each PNG holds the seed, frame, world size, scale and version as text.

## Motivation

Files get renamed and lose their seed. Without the settings, a picture cannot be painted again.

## Scope

In scope:

- Text fields in the PNG
- The version of accent-paintr
- The git commit of the painting, if there is one

Out of scope:

- A command that reads the file and paints it again

## Design

Write PNG text chunks. Do not store folder or user names, because people publish these files.

## Open Questions

- Should the commit be stored by default?
