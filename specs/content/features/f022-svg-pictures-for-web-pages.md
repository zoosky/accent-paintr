---
title: "SVG pictures for web pages"
uid: 01a2c308-b48b-74eb-bc2b-d5f75823ff5b
alias: f022
state: "proposed"
priority: "high"
complexity: "medium"
epic: "e006"
date: 2026-12-29
lead: "Return an SVG as a text that can be placed inside of a page."
dependencies: ["f021"]
acceptance:
  - text: "A program gets the SVG as a text, without a file"
    done: false
  - text: "Two pictures in one page do not share an id"
    done: false
  - text: "The same painting and seed give the same bytes, also on another system"
    done: false
  - text: "A picture above the size limit gives an error that says how large it is"
    done: false
  - text: "Nothing in the SVG is removed by the filter of Accent"
    done: false
file_refs: ["src/svg.rs"]
related: ["f012"]
---

## Overview

A function that paints one frame and returns an SVG for a web page.

## Motivation

`src/svg.rs` writes files for print. Inside of a page, three things go wrong:

- The names `gradient-1`, `clip-1`, `image-1` and `place-1` are the same in each picture. With two pictures in a page, the second one uses the gradients of the first
- A file can have up to 1 GB
- Numbers have up to 6 digits, which nobody sees on a screen

## Scope

In scope:

- A prefix for all ids, from the caller. Accent gives one to each picture as `diagram-id`
- A size limit, 200 kB if nothing else is set
- Fewer digits, set by the size of the picture on the screen
- Images as a link instead of their content, see f031
- A title and a description for screen readers

Out of scope:

- Text as letters instead of paths. The fonts would differ between computers

## Design

The test in e008 has shown that Accent keeps links to photos and `mix-blend-mode`. A copy of a few rules of its filter in the tests is not enough, because they can change. Run the check in f030 with the real Accent.
