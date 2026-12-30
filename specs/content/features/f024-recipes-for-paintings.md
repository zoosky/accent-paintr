---
title: "Recipes for paintings"
uid: 01a2c308-b4b2-763d-a6c8-54d2b557f42b
alias: f024
state: "done"
priority: "high"
complexity: "medium"
epic: "e007"
date: 2026-12-29
lead: "Name a painting and its values in a few lines of text."
dependencies: ["f021"]
acceptance:
  - text: "A recipe sets each parameter of a painting, its seed and its size"
    done: true
  - text: "A mistake gives an error with the line, and what is possible there"
    done: true
  - text: "The same recipe gives the same picture"
    done: true
  - text: "The preview can copy its current values as a recipe"
    done: true
  - text: "A recipe cannot use more time, memory or paths than the caller allows"
    done: true
file_refs: ["accent-paintr-core/src/recipe.rs", "accent-paintr-core/src/parameters.rs", "accent-paintr-core/tests/core.rs", "src/parameters.rs"]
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

All that a recipe accepts has the same meaning in YAML. Everything else is an error, for example a value with `: ` and without quotes. The names `version` and `script` are not free, because f036 needs them.

The caller gives the photos, because the plugin cannot read files. The recipe contains only a name.

**The seed.** The title gives a number with FNV-1a, which this library calculates itself. A test keeps the result, because a change would change the pictures in old articles.

**The limits.** The library counts pixels, paths and points. More than the limit is an error, never a part of a picture. These numbers also limit the memory, but the library does not measure it. The caller can give a function that stops the painting. The code of a painting runs to its end, but it paints nothing more. An endless loop in a painting is not stopped, because paintings are part of the program.

**The copied recipe** has all values, also those that are the default. So the picture stays the same if a default changes.
