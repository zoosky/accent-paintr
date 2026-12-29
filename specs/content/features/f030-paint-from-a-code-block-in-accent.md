---
title: "Paint from a code block in Accent"
uid: 01a2c308-b52d-7776-84c9-476b53e5d2f7
alias: f030
state: "proposed"
priority: "high"
complexity: "medium"
epic: "e008"
date: 2026-12-29
lead: "A plugin that turns a recipe in an article into a picture."
dependencies: ["f022", "f024", "f025"]
acceptance:
  - text: "A `paintr` code block gives a picture in `accent build` and in `accent serve`"
    done: false
  - text: "Two blocks in one page do not change each other"
    done: false
  - text: "A mistake shows the line and what is possible"
    done: false
  - text: "Two builds give the same bytes"
    done: false
  - text: "A picture without a photo takes less than 1 s, and the load time of the plugin is measured"
    done: false
  - text: "The plugin has no access to files, the network or services of the host"
    done: false
file_refs: []
related: ["f031", "f035"]
---

## Overview

````markdown
```paintr
style: rings
title: The quiet hours before a storm
```
````

The first step in an article: art and a title, without a photo.

## Motivation

This works with Accent as it is, and shows early if the core works in the sandbox.

## Scope

In scope:

- The style `rings` as the first one. The others follow with f029
- A crate `plugin/` for the world `diagram-plugin-v2`. Accent 0.30.0-rc.9 is the first version with it
- Limits for size, number of paths and time, because a site can show articles of other people
- A test with the real Accent in each push

Out of scope:

- Photos, see f031
- Covers, see f033
- Scripts, see f036

## Design

`diagram-plugin-v2` gives an id for each picture, which f022 needs, and takes a title and a description. `accent plugin new --surface diagram` writes the frame of such a plugin.

The title is in the recipe, because Accent does not give the title of the page to this kind of plugin, only its address. If the author changes the title of the article, the block stays as it is. Covers in f033 do not have this problem.

`accent build` and `accent serve` keep the picture in a cache. Its key has the whole recipe, so a new seed gives a new picture.
