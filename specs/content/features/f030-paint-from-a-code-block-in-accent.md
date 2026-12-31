---
title: "Paint from a code block in Accent"
uid: 01a2c308-b52d-7776-84c9-476b53e5d2f7
alias: f030
state: "in_progress"
priority: "high"
complexity: "medium"
epic: "e008"
date: 2026-12-29
lead: "A plugin that turns a recipe in an article into a picture."
dependencies: ["f022", "f024", "f025"]
acceptance:
  - text: "A `paintr` code block gives a picture in `accent build` and in `accent serve`"
    done: true
  - text: "Two blocks in one page do not change each other"
    done: true
  - text: "A mistake shows the line and what is possible"
    done: true
  - text: "Two builds give the same bytes"
    done: true
  - text: "A picture without a photo takes less than 1 s, and the load time of the plugin is measured"
    done: true
  - text: "The plugin has no access to files, the network or services of the host"
    done: true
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

- All styles of f029 and f043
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

## Results

The plugin is in `plugin/`. The script `plugin/tests/run.sh` tests it with Accent 0.30.0-rc.9, in `accent build` and in `accent serve`. GitHub runs it for each push.

- **Size:** the plugin has 2.2 MB. This includes the font Instrument Sans.
- **Time:** we measured on a Mac with an Apple processor. One picture adds 10 ms to 70 ms to the build of a site. The plugin loads in approximately 150 ms.
- **Sandbox:** a test build of the plugin found no files, no environment variables and no network. The clock works, thus the limit of 3 s works too. Accent itself stops a plugin after 5 s, but its message does not help the author.
- **Width:** the theme does not make a wide picture smaller. Thus the plugin sets `max-width: 100%` in the SVG.

A picture can have a maximum of 2 MB. Thus each style works with its usual values. Only `strokes` and `print` can be too large, with the preset `fine`. All styles have 1200 by 630 units here, with six different titles:

| Style | Usual values | `calm` | `bold` | `fine` |
|---|---|---|---|---|
| `rings` | 41 kB | 28 kB | 28 kB | 65 kB |
| `field` | 305 kB | 136 kB | 56 kB | 708 kB |
| `strokes` | 346 kB | 106 kB | 46 kB | 2,632 kB |
| `blocks` | 23 kB | 23 kB | 22 kB | 27 kB |
| `layers` | 115 kB | 78 kB | 96 kB | 189 kB |
| `print` | 1,804 kB | 1,025 kB | 200 kB | 4,384 kB |
| `network` | 209 kB | 88 kB | 89 kB | 622 kB |

The numbers are the largest of the six pictures. Compressed pictures have approximately a third of the size.

The SVG is a part of the page, thus Accent cannot send a smaller one to a small screen. For JPEG and PNG files, Accent makes images of different widths, and the browser selects one. Thus styles with many details, such as `print`, are better as image files. This is possible after f033 or f034.

## Open Questions

- Accent uses the text of the code block as the description of a page that has no other text before it. This is a change in Accent.
