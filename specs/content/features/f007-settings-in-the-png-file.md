---
title: "Settings in the PNG file"
uid: 01a2bf4e-2378-718d-9334-864203660097
alias: f007
state: "done"
priority: "medium"
complexity: "low"
epic: "e003"
date: 2026-12-29
lead: "A picture knows how it was made."
dependencies: []
acceptance:
  - text: "A PNG reader shows seed, frame, size, scale and version"
    done: true
  - text: "The file contains no personal data"
    done: true
  - text: "Painting with these settings gives the same picture"
    done: true
file_refs: ["src/settings.rs", "src/render.rs"]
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

The text `Settings` has all options for the command line that paint the same picture again. A frame that was saved from the preview gets a `--delay`, so that it is painted with the same number. Only frame 0 has no settings, because exports start with frame 1.

Paintings now get the same number of frames in the setup, in each frame and in the preview. Without `--frames`, it is `None`, also when saving to file.

The commit is stored by default, because it says nothing about a person. It is only there if the painting was started with cargo, which says where its project is. The current folder can belong to another project.
