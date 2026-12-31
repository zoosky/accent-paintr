---
title: "Three more illustration styles"
uid: 01a2cbbb-9e37-75c9-8e9a-72ebd6010a4c
alias: f043
state: "done"
priority: "medium"
complexity: "medium"
epic: "e007"
date: 2026-12-31
lead: "Paper hills, a print with two inks, and a network of points."
dependencies: ["f029"]
acceptance:
  - text: "Three styles, each with and without a photo"
    done: true
  - text: "They have the common parameters and the presets of the first four styles"
    done: true
  - text: "The contrast of each title is at least 4.5 in a test with many photos and colors"
    done: true
  - text: "The owner has approved the test sheet"
    done: true
file_refs: ["accent-paintr-core/src/styles"]
related: ["f028"]
---

## Overview

The owner approved the first four styles and asked for three more:

| Style | Without a photo | With a photo |
| --- | --- | --- |
| `layers` | Hills of cut paper with soft shadows, and a sun | The photo is the sky, and the hills have its strongest color |
| `print` | Dots of two inks show a ball and waves | The photo as a print with two inks |
| `network` | Points around the title, joined by thin lines | More points at the edges in the photo, on a dark copy of it |

This feature came after the end of the epic. The rules of f029 apply to it.

## Design

Each style is a file in the folder `styles` of the core.

- `layers` puts the title on the first hill. The hill has one color, so the contrast does not depend on the photo.
- `print` has at most 30,000 dots for each ink. All dots of an ink are one path.
- `network` paints at most 8,000 points. It leaves out all lines that go through the space of the title.

A test with 57 photos and 26 main colors painted 1,068 pictures, also with presets and as tall pictures. The lowest contrast was 5.0. The owner approved the test sheet on 2026-12-31.
