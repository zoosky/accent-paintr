---
title: "Looks for photos"
uid: 01a2c308-b4eb-701c-80e5-812f5b12aeaf
alias: f027
state: "proposed"
priority: "medium"
complexity: "medium"
epic: "e007"
date: 2026-12-29
lead: "Give different photos one style, for example with two colors."
dependencies: ["f021"]
acceptance:
  - text: "Duotone, tint, gray and shade work, each with a strength"
    done: false
  - text: "Each look is the same as an SVG filter and in pixels, within 2 of 255 steps"
    done: false
  - text: "A look works on a photo that is only linked"
    done: false
  - text: "Three very different photos look like one series with the same look"
    done: false
file_refs: ["src/picture.rs", "src/svg.rs"]
related: ["f018", "f022"]
---

## Overview

Change the colors of a photo before anything is painted on it. Duotone maps dark parts to one color and bright parts to another one.

## Motivation

Photos in articles come from different cameras and people. With one look for all, a site has a style, even if the photos do not match. It is also what makes a photo and the art on top belong together.

## Scope

In scope:

- Duotone, tint, gray and shade
- Colors that are taken from the photo, for the art and the letters

Out of scope:

- Changes to a part of the photo

## Design

Accent keeps the SVG filters `feColorMatrix` and `feComponentTransfer`. So a look also works in f031, where the plugin never sees the photo. SVG filters calculate in linear light if nothing else is set. Set `color-interpolation-filters` to `sRGB`, and use the same math for pixels.
