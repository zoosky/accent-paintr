---
title: "Recipes for paintings"
uid: 01a2c308-b4b2-763d-a6c8-54d2b557f42b
alias: f024
state: "proposed"
priority: "high"
complexity: "medium"
epic: "e007"
date: 2026-12-29
lead: "Name a painting and its values in a few lines of text."
dependencies: ["f021"]
acceptance:
  - text: "A recipe sets each parameter of a painting, its seed and its size"
    done: false
  - text: "A mistake gives an error with the line, and what is possible there"
    done: false
  - text: "The same recipe gives the same picture"
    done: false
  - text: "The preview can copy its current values as a recipe"
    done: false
  - text: "A recipe cannot use more time, memory or paths than the caller allows"
    done: false
file_refs: ["src/parameters.rs", "accent-paintr_derive/src/lib.rs"]
related: ["f007", "f013"]
---

## Overview

```yaml
style: rings
title: The quiet hours before a storm
photo: storm.jpg
seed: 42
color: "#ff7a3d"
```

The style is the name of a painting. All other lines are its parameters, which f013 has already: name, kind, limits, default and help.

## Motivation

In an article, there is no command line and no slider. The parameters from f013 already know everything that is needed to read a text and to explain a mistake.

## Scope

In scope:

- A list of paintings, each with a name and its parameters
- New kinds of parameters: a text, a color and a photo. The panel and the command line get them too
- "Copy as recipe" in the preview, so a designer can find good values with sliders and paste them into an article
- A default seed from the title, so two articles look different without a seed

Out of scope:

- Code. f036 adds a script below the recipe

## Design

Only lines with `name: value`, a small part of YAML. That needs no library, and authors know it from the top of their articles.

If the title changes and the seed comes from it, the whole picture changes. An author who likes a picture writes the seed down. The error text and the guide have to say so.
