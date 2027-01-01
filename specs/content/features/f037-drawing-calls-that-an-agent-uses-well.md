---
title: "Drawing calls that an agent uses well"
uid: 01a2c3b3-2acd-7179-94e0-3fd9dd7c95ae
alias: f037
state: "in_progress"
priority: "high"
complexity: "medium"
epic: "e009"
date: 2026-12-29
lead: "Few calls that are hard to use wrongly, and a title that stays readable."
dependencies: ["f025", "f036"]
acceptance:
  - text: "Art of a script never makes the title hard to read. The contrast is at least 4.5 to 1"
    done: true
  - text: "All calls fit into a description of one page, which is made from the code"
    done: true
  - text: "A small model writes 20 scripts from the description. At least 18 work after one correction"
    done: true
  - text: "A wrong value gives an error that shows a right one"
    done: true
  - text: "A script that paints over a photo works with f031"
    done: true
file_refs: []
related: ["f026", "f027", "d005"]
---

## Overview

The first version has 14 calls:

| Group | Calls |
| --- | --- |
| Shapes | `background`, `line`, `curve`, `polygon`, `circle`, `rect` |
| Chance | `random`, `noise`, `pick` |
| Color | `mix`, `palette` |
| Title | `title`, `free` |
| Photo | `photo` |

`fade` is not in the first version, because each shape has an opacity.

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

The shade has only the strength that the contrast needs. Without a color from the script, the letters are dark or bright, as the art behind them permits. The 39 test scripts of d005 that paint have a contrast of 4.79 or more.

The third step works without the help of the script, so it is the one that counts.

**Forgiving where it is safe.** Whole numbers and decimals are the same for all calls. Points outside of the picture are fine. The width of a line and the opacity have a default.

**Strict where a mistake is hidden.** An unknown color or place gives an error with an example. A script that paints nothing gives an error. A photo in the recipe that the script does not show gives an error too.

The description is for people too. It goes into the guide, and into a skill of Accent, see f038.

## The test with a small model

On 2027-01-01, the local model Inkling 2 Mini wrote 20 recipes with scripts from `script::describe()`. The rules were fixed before the first script, and no person changed a script.

- 18 of 20 worked at the first attempt, and 19 after one correction.
- The contrast of the titles was 4.92 or more.
- The two scripts that failed wrote `random([0, W])` in place of `random(0, W)`. One of them also declared two variables in one `let`. The square brackets in the description possibly cause the first mistake, because they show which arguments are optional.
