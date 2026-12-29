---
title: "Text and fonts"
uid: 01a2bf4e-23bc-7674-a948-cc0e131aaa0a
alias: f014
state: "proposed"
priority: "medium"
complexity: "medium"
epic: "e005"
date: 2026-12-29
lead: "Paint letters as paths."
dependencies: []
acceptance:
  - text: "A line of text can be filled and stroked"
    done: false
  - text: "The same font file gives the same picture on every computer"
    done: false
  - text: "The guide has a tested example"
    done: false
file_refs: ["src/path.rs", "src/paint.rs"]
related: []
---

## Overview

Text from a font file becomes paths that can be filled, stroked, moved and shaded.

## Motivation

There is no way to paint text. p5.js and others have it.

## Scope

In scope:

- TTF and OTF files
- Size, position and alignment of a line
- Access to the outline of each letter

Out of scope:

- Line breaking and paragraphs
- Fonts installed on the system, because they differ between computers

## Design

Read the outlines with a maintained font crate and return them as path events, which already implement `Paint`.
