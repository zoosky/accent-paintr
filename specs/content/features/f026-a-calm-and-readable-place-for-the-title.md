---
title: "A calm and readable place for the title"
uid: 01a2c308-b4d8-7369-a6a1-96b6ae878e03
alias: f026
state: "done"
priority: "high"
complexity: "medium"
epic: "e007"
date: 2026-12-29
lead: "Choose where the title goes, and its color, from the photo."
dependencies: ["f021", "f025"]
acceptance:
  - text: "The contrast between the letters and the photo is at least 4.5 to 1 behind the whole title"
    done: true
  - text: "A set of 20 different photos shows a readable title on each one"
    done: true
  - text: "The author can set the place, and the contrast is still kept"
    done: true
  - text: "The same photo gives the same place"
    done: true
file_refs: ["accent-paintr-core/src/place.rs", "examples/docs_photo_titles.rs"]
related: ["f018"]
---

## Overview

Look at the pixels behind the title. Take the calmest place, choose dark or light letters, and add only as much shade as the contrast needs.

## Motivation

Text on photos is often hard to read. The usual fix is a dark layer over the whole photo, which makes each picture look dull.

## Scope

In scope:

- A map of the photo that says how busy and how bright each part is
- A soft shade behind the title, in the color of the photo
- The contrast that WCAG asks for in normal text. Titles are large and would need only 3 to 1, but the picture gets smaller on phones

Out of scope:

- Finding faces or things. That needs a trained model

## Design

The test compared four corners by the difference between neighboring pixels, and that found the sky in the photo. For the real feature, measure each place where the title fits, and prefer the usual places, such as the lower left, if two are similar.

Measure the contrast after the shade and the art are painted, not before, and at the worst place, not on average.

Without pixels, as in f031, this cannot work. There, the author sets the place, and the shade is as strong as the brightest photo needs.

As built:

- `PlacedImage::title` compares 15 places: three columns, and five heights in each. The score is the change of brightness in small squares and in the full area. The lower left has an advantage
- The ten percent of the squares with the largest changes count more. Thus, the title does not cover a small boat in a calm sea, if there is a different place
- The contrast is calculated for groups of similar colors, with the worst color in each group
- Browsers mix half-transparent colors in sRGB, and the graphics card mixes light. The shade is sufficient for both
- A dark shade multiplies the colors. A dark layer with opacity would need 83 % in linear light, and a bright layer looks like fog. Dark letters are only used where the photo is bright
- Each pixel of the original photo behind the title counts. Thus, the contrast is sufficient in all sizes. The goal is 12 % higher than 4.5, because programs mix colors in different ways
- The strength of the shade has one direction, up or across. It covers the smaller part of the picture

Test with 57 photos of the owner in three formats: the lowest measured contrast in 171 pictures was 5.0. The photos show snow, fog, night, markets, bookshelves, patterns and close views. Eight of them are in `examples/photos/`, with their own license. The test in the repository uses four.

On a portrait, the title can cover the face. The author sets the place then.
