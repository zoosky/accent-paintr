---
title: "Illustration styles"
uid: 01a2c308-b519-74e2-89c0-194af3a6efa3
alias: f029
state: "in_progress"
priority: "high"
complexity: "high"
epic: "e007"
date: 2026-12-29
lead: "Four finished designs that work with any title."
dependencies: ["f024", "f025", "f026", "f027"]
acceptance:
  - text: "Four styles, each with and without a photo"
    done: true
  - text: "Each style works at 1200 by 630, 1600 by 900 and as a square"
    done: true
  - text: "A test sheet shows each style with 5 titles and 5 photos, and the owner has approved it"
    done: false
  - text: "Each style has at most 9 parameters"
    done: true
  - text: "Each picture has a description for screen readers"
    done: true
file_refs: ["accent-paintr-core/src/styles.rs"]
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

The styles are in the module `styles` of the core, because a plugin needs them too. The program gives them the font. The examples `style_*` show them in the desktop tool.

All styles have six parameters in common, and two or three of their own. The owner asked for `thickness`, so the limit is now 9 parameters. So a recipe continues to work with another style.

The example `styles_sheet` paints the test sheet: each style with 5 titles, 5 photos and no photo, in three sizes, and with all sets of colors. The owner has not approved it yet.

A test with 57 photos and 26 main colors painted 872 pictures from recipes. The lowest measured contrast between the letters and the pixels behind them was 4.9. A second test with presets, thick lines and tall pictures painted 552 more. None was below 5.0.

The owner also asked for these points:

- Each style has the presets `calm`, `bold` and `fine` for a series of articles.
- Pictures that are much taller than wide have the title in the middle, where programs for short videos put nothing.
- `Font` reads the WOFF2 files of a website, with their weights. A plugin can thus use the fonts of the theme.
