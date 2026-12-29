---
title: "Drawing calls that an agent uses well"
uid: 01a2c3b3-2acd-7179-94e0-3fd9dd7c95ae
alias: f037
state: "proposed"
priority: "high"
complexity: "medium"
epic: "e009"
date: 2026-12-29
lead: "Few calls that are hard to use wrongly, and a title that stays readable."
dependencies: ["f025", "f036"]
acceptance:
  - text: "Art of a script never makes the title hard to read. The contrast is at least 4.5 to 1"
    done: false
  - text: "All calls fit into a description of one page, which is made from the code"
    done: false
  - text: "A small model writes 20 scripts from the description. At least 18 work after one correction"
    done: false
  - text: "A wrong value gives an error that shows a right one"
    done: false
  - text: "A script that paints over a photo works with f031"
    done: false
file_refs: []
related: ["f026", "f027", "0005"]
---

## Overview

The first version has about 15 calls:

| Group | Calls |
| --- | --- |
| Shapes | `background`, `line`, `curve`, `polygon`, `circle`, `rect` |
| Chance | `random`, `noise`, `pick` |
| Color | `mix`, `fade`, `palette` |
| Title | `title`, `free` |
| Photo | `photo` |

## Motivation

The calls decide if the pictures are good, more than the language. The test in e009 had eight calls, and showed what is missing:

- Art ran through the title in 8 of 12 pictures, although the description warned about it
- All six JavaScript scripts wrote their own function to mix two colors, and it was the only place where they failed

## Scope

In scope:

- The calls, their description, and examples that differ from each other
- Protection of the title

Out of scope:

- Free text at any place. Letters are only for the title and a second line, see f025

## Design

**The title comes first.** The recipe says where the title goes, so its box is known before the script runs. Then there are three steps of protection:

1. `free(x, y)` says if a place is outside of the title. A script can bend its art around it
2. The title is always painted last, wherever the script calls it
3. If the contrast behind the letters is too low, a soft shade in the color of the background is added, as in f026

The third step works without the help of the script, so it is the one that counts.

**Forgiving where it is safe.** Whole numbers and decimals are the same for all calls. Points outside of the picture are fine. The width of a line and the opacity have a default.

**Strict where a mistake is hidden.** An unknown color or place gives an error with an example. A script that paints nothing gives a warning.

The description is for people too. It goes into the guide, and into a skill of Accent, see f038.
