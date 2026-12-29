---
title: "Illustration styles"
uid: 01a2c308-b519-74e2-89c0-194af3a6efa3
alias: f029
state: "proposed"
priority: "high"
complexity: "high"
epic: "e007"
date: 2026-12-29
lead: "Four finished designs that work with any title."
dependencies: ["f024", "f025", "f026", "f027"]
acceptance:
  - text: "Four styles, each with and without a photo"
    done: false
  - text: "Each style works at 1200 by 630, 1600 by 900 and as a square"
    done: false
  - text: "A test sheet shows each style with 5 titles and 5 photos, and the owner has approved it"
    done: false
  - text: "Each style has at most 8 parameters"
    done: false
  - text: "Each picture has a description for screen readers"
    done: false
file_refs: ["examples"]
related: ["f028"]
---

## Overview

The paintings that the plugin contains. A proposal for the first four:

| Style | Without a photo | With a photo |
| --- | --- | --- |
| `rings` | Fine arcs around a point next to the title | The arcs on top, in a color that fits |
| `field` | Lines that flow around the title | The lines take their colors from the photo |
| `strokes` | Large strokes in the colors of the site | The photo, painted again (f028) |
| `blocks` | Shapes with two colors, like a printed poster | The photo inside of the shapes, in duotone |

## Motivation

The gallery shows what is possible, but those paintings use shaders and have no place for a title. Most authors will never write a painting, so the styles are the product.

## Scope

In scope:

- The four styles, as normal paintings that also run in the desktop tool
- Sets of colors, and the main color of a site as a parameter

Out of scope:

- Styles with shaders
- Styles from an agent or of a site, see f036 and f041

## Design

Art and title should know each other: lines flow around the letters, arcs start next to the title. `outline` and the bounding box from f025 make that possible, and it is what makes a picture look designed.

`strokes` needs f028. It can follow after the other three.
