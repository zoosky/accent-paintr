---
title: "Title and art over an uploaded photo"
uid: 01a2c308-b540-75de-a0eb-844b4969f17e
alias: f031
state: "proposed"
priority: "high"
complexity: "medium"
epic: "e008"
date: 2026-12-29
lead: "Paint over a photo of the article without reading it."
dependencies: ["f027", "f030"]
acceptance:
  - text: "`photo: storm.jpg` finds the photo next to the article"
    done: false
  - text: "The photo has the size of the picture in `accent build`, not the size of the upload"
    done: false
  - text: "It works on a site in a subfolder, with folders that have a number, and in several languages"
    done: false
  - text: "A replaced photo is shown after the next build, without clearing the cache of Accent"
    done: false
  - text: "Only photos of the site work, no address of another server"
    done: false
  - text: "The title is readable on a white and on a black photo"
    done: false
file_refs: []
related: ["f026", "f032"]
---

## Overview

````markdown
```paintr
style: rings
title: The quiet hours before a storm
photo: storm.jpg
place: top left
look: duotone
```
````

The plugin paints the title, the art and a shade. The photo itself is only a link in the SVG, and the browser of the reader loads it.

## Motivation

This gives the main result, a title over an uploaded photo, without any change in Accent. The SVG had 16 kB in the test, or 6 kB compressed.

It also avoids the three problems of reading the photo, see e008: the memory, the old picture in the cache, and access to files.

## Scope

In scope:

- The link, with the size, the crop and JPEG as the format
- Looks from f027, as SVG filters
- The place of the title as a parameter

Out of scope:

- Everything that needs the pixels: a calm place, colors of the photo and strokes. That is f032

## Design

The link is `/content-media/<page>/<photo>?w=1200&h=630&fit=cover&fmt=jpeg`. Accent makes the smaller file, also for a static site. The test did this with a site in a subfolder. The address of the page comes from the host as `page-path`. Folders with a number and other languages are not tested yet.

JPEG, because the WebP file of Accent was 5 times as large.

The plugin cannot know if the photo exists. A missing one is a warning of `accent build`, and an empty area in the page.

## Open Questions

- An SVG in a page cannot offer a smaller photo to phones, as `srcset` does. Is one size enough, or should the plugin return two pictures?
