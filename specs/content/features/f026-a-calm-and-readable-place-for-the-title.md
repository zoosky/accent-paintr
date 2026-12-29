---
title: "A calm and readable place for the title"
uid: 01a2c308-b4d8-7369-a6a1-96b6ae878e03
alias: f026
state: "proposed"
priority: "high"
complexity: "medium"
epic: "e007"
date: 2026-12-29
lead: "Choose where the title goes, and its color, from the photo."
dependencies: ["f021", "f025"]
acceptance:
  - text: "The contrast between the letters and the photo is at least 4.5 to 1 behind the whole title"
    done: false
  - text: "A set of 20 different photos shows a readable title on each one"
    done: false
  - text: "The author can set the place, and the contrast is still kept"
    done: false
  - text: "The same photo gives the same place"
    done: false
file_refs: ["src/picture.rs", "src/text.rs"]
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
