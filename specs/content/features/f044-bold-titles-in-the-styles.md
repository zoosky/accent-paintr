---
title: "Bold titles in the styles"
uid: 01a2cc1b-ebab-713a-a2fd-909851e554dc
alias: f044
state: "in_progress"
priority: "medium"
complexity: "low"
epic: "e008"
date: 2026-12-31
lead: "A line in a recipe that makes the title bold."
dependencies: ["f029", "f043"]
acceptance:
  - text: "All styles have the parameter `weight` with `auto`, `normal` and `bold`"
    done: true
  - text: "Pictures without this parameter do not change"
    done: true
  - text: "A font without this weight gives an error that names the parameter"
    done: true
  - text: "It works in a `paintr` code block"
    done: true
file_refs: ["accent-paintr-core/src/styles.rs"]
related: ["f030"]
---

## Overview

```yaml
style: layers
title: The quiet hours before a storm
weight: bold
```

Only the title changes. The second line keeps its font.

## Design

With `auto`, the title has the font that the program gives. Thus a website with bold headings continues to get bold titles. `normal` is the weight 400 and `bold` is 700, as in CSS.

The font of the plugin has all weights in one file, thus the plugin does not get larger.

Out of scope:

- Italic letters. They need a second font file in the plugin
- Bold words in a title. A line of text has only one font at this time
