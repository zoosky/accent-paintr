---
title: "Save the picture from the preview"
uid: 01a2bf4e-2344-72c7-8843-afc93284cc81
alias: f002
state: "proposed"
priority: "high"
complexity: "medium"
epic: "e002"
date: 2026-12-29
lead: "Press S to keep the picture on screen."
dependencies: ["b001", "f001"]
acceptance:
  - text: "S saves the frame that is on screen"
    done: false
  - text: "The file has the size of width and height times scale"
    done: false
  - text: "A second S does not overwrite the first file"
    done: false
  - text: "The terminal shows where the file is"
    done: false
file_refs: ["src/render.rs"]
related: []
---

## Overview

S saves the current frame as a PNG file, at the scale of the export and with the seed in its name.

## Motivation

Today a person has to close the window and start again with the right seed, frame and options.

## Scope

In scope:

- The S key
- A file name with seed and frame that never overwrites a file
- The path of the file in the terminal

Out of scope:

- A dialog to choose a folder

## Design

Paint the frame again into a texture of export size, because the preview texture has the size of the window. This needs the state of the random numbers from the start of the frame. The preview reads its colors differently, so share the conversion from b001.

## Open Questions

- Which folder is used without `--output`?
- How is a painting that keeps its own state painted again for the same frame?
