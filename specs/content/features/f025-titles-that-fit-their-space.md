---
title: "Titles that fit their space"
uid: 01a2c308-b4c5-74db-836e-921b647aef08
alias: f025
state: "done"
priority: "high"
complexity: "medium"
epic: "e007"
date: 2026-12-29
lead: "Break a title into lines and find its largest size."
dependencies: ["f021"]
acceptance:
  - text: "Titles from 1 to 20 words fit into the space that they get"
    done: true
  - text: "Lines have a similar length, and no line has only one short word if that can be avoided"
    done: true
  - text: "A title that would be too small to read gives an error with the longest length that works"
    done: true
  - text: "A letter that the font does not have gives an error that names it"
    done: true
  - text: "The result is the same on each computer"
    done: true
file_refs: ["accent-paintr-core/src/title.rs", "examples/docs_titles.rs"]
related: ["f014"]
---

## Overview

A block of text that gets a space instead of a font size:

- It tries where the lines can break and takes the way with the largest letters
- It has a largest and a smallest size
- It returns the space that it used, so that a painting can react to it

## Motivation

`Text` is a single line with a fixed size. In an article, nobody corrects a title that is too long.

## Scope

In scope:

- Several lines, left, centered or right
- A second text in another size, such as the name of the section or the author
- Its bounding box and the outline of all letters, for art that goes around the title

Out of scope:

- Long texts, and hyphens inside of words
- Texts that mix directions

## Design

The test tried all breaks for up to five lines. That is quick for 6 words, but the number of ways grows fast: 20 words in 5 lines have 3876. Use a search that keeps only the best break for each number of words.

Pictures get small on phones. A title of 64 pixels in a picture of 1200 pixels has 19 pixels on a phone that is 360 pixels wide. So letters should be at least 4 % of the width of the picture.

The plugin contains its fonts. Instrument Sans, which the guide uses, has 194 kB and a free license, but no Cyrillic, Greek or Asian letters.

As built:

- `Font::title` gets the text, a `Rect` and a `TitleStyle`. It returns a `Title` with its lines, its size, `bounds` and `outline`
- For each number of lines, a first search finds the largest letters. A second search uses this size and finds the lines that are most alike
- A line with one short word is permitted only if the letters would otherwise be below 60 % of the possible size
- The size is found from the outlines of the letters, not only from their widths. So letters with accents also stay in the space
- One test compares the size with that of all possible breaks. Another test compares the numbers of a title on each system, also in WebAssembly
- A no-break space keeps two words together. A zero-width space permits a break in scripts without spaces

## Open Questions

- Can a site use its own font? Accent would have to give the file to the plugin, as with photos in f032. Only TTF and OTF files work, and many sites have only WOFF2.
