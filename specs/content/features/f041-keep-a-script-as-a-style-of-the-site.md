---
title: "Keep a script as a style of the site"
uid: 01a2c3b3-2b9e-70f7-adaa-f9d19e51bc60
alias: f041
state: "proposed"
priority: "medium"
complexity: "medium"
epic: "e009"
date: 2026-12-29
lead: "Turn a good picture into a style for all articles."
dependencies: ["f024", "f037"]
acceptance:
  - text: "A script can name its parameters, with limits and a default"
    done: false
  - text: "The site keeps scripts as files, and a recipe uses one by its name"
    done: false
  - text: "A changed script changes all pictures that use it, also with a cache from before"
    done: false
  - text: "Covers from f033 can use such a style"
    done: false
  - text: "The desktop tool shows the parameters of a script as sliders"
    done: false
file_refs: []
related: ["f013", "f029", "f033", "f035"]
---

## Overview

An agent has painted a picture that fits the site. The owner wants the same look for each article, with another title, seed and color:

````markdown
```paintr
style: harbor
title: What the tide brings
boats: 5
```
````

## Motivation

Without this, a site that wants its own style has to build a plugin in Rust. With it, a sentence to the agent is enough, and the pictures of a site belong together.

## Scope

In scope:

- Parameters in a script: `let boats = param("boats", 3, 0, 12);`
- A place for the scripts of a site

Out of scope:

- Sharing styles between sites. Copying a file is enough at first

## Design

`param` gives the name, the default and the limits. That is the same information as in f013, so sliders and error messages work without extra code.

The plugin cannot read files, and it should stay like that. Accent gives a plugin its settings from the configuration of the site, and they are part of the key of the cache, so a changed script gives new pictures. Long scripts do not fit well into a configuration file. The function of f032, which gives photos to a plugin, could give text files too. Decide this together with f032.

## Open Questions

- Is there a limit for the length of the settings of a plugin?
