---
title: "Illustrations with text and photos"
uid: 01a2c308-9b63-7209-a213-9a9070ccdecf
alias: e007
state: "in_progress"
date: 2026-12-29
lead: "Pictures that are designed from a title, a photo and a seed, without a person who places anything."
related: ["f024", "f025", "f026", "f027", "f028", "f029", "e006", "e008"]
---

## Overview

Today, a person writes a painting and looks at it until it is right. An illustration for an article is made without that: the title and the photo are different each time, and nobody corrects the result. So the painting has to decide by itself how large the title is, where it goes, and how it stays readable.

These features belong to the library. They also work in the desktop tool, where a designer sets the values with sliders.

## Problem

- `Text` is a single line with a fixed size. A title can have 2 or 20 words.
- `Image` can be asked for the color at one place, but nothing uses the photo to choose a place or a color.
- The values of a painting can be set on the command line, but not from a text in an article.

## What a test has shown

A test on 2026-12-29 painted the title "The quiet hours before a storm" over a landscape photo, at 1200 by 630 pixels. It chose the place for the title, its size, the line break, and black or white ink from the pixels alone.

| Step | Time in the sandbox | Memory |
| --- | --- | --- |
| Title and rings as SVG, from small pixels | 12 ms | 3 MiB |
| Brush strokes as SVG, from small pixels | 16 ms | 5 MiB |
| Title and rings as JPEG | 119 to 130 ms | 15 MiB |
| Brush strokes as JPEG | 169 to 187 ms | 12 MiB |

The times are from one run on an Apple computer.

**What the test has not shown.** It had its own code for text and SVG, not that of the library. It used one photo and one title. Titles that are very long, or photos without a calm place, are not tested.

## Target

- Any title from 1 to 20 words gives a readable picture over any photo, or a clear error.
- The same recipe always gives the same picture.
- The first styles look designed, not only generated.

## Risks

- Taste cannot be tested. A person has to look at a sheet with many titles and photos before a style is released.
- Styles can grow without end. Start with four.
