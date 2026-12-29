---
title: "Accent gives plugins scaled photos"
uid: 01a2c308-b554-7401-9efd-9069ac2d5219
alias: f032
state: "proposed"
priority: "medium"
complexity: "high"
epic: "e008"
date: 2026-12-29
lead: "A change in Accent: a plugin asks for a photo in the size it needs."
dependencies: ["f031"]
acceptance:
  - text: "A plugin gets the pixels of a photo of the page, not larger than it asked for"
    done: false
  - text: "A photo with 24 megapixels works within 64 MiB"
    done: false
  - text: "A replaced photo gives a new picture, in `accent build` and in `accent serve`, also with a cache from before"
    done: false
  - text: "It works on a server that only publishes"
    done: false
  - text: "A plugin without this right cannot ask, and no plugin can read a file that is not a photo of the site"
    done: false
  - text: "Plugins that were built for older versions still load"
    done: false
file_refs: []
related: ["f026", "f028", "d004"]
---

## Overview

**This is a change in the repository of Accent.** It needs a spec there before the work starts. This page describes what the plugin needs.

## Motivation

A calm place for the title (f026), matching colors (f027) and strokes (f028) need the pixels. With what Accent has today, a plugin can only read the file itself:

- A photo with 24 megapixels does not fit into 64 MiB
- After a photo was replaced, the page kept the old picture
- A server that only publishes gives no access to files
- The plugin could read all content of the site

## Scope

In scope:

- One function of the host, which a plugin has to ask for in `plugin.toml`
- An entry in the cache for each photo that was used

Out of scope:

- Writing photos
- More memory for plugins

## Design

A proposal for the interface:

```wit
/// Photos of the site, in the size that the plugin needs.
interface media {
    record picture {
        width: u32,
        height: u32,
        /// The size of the file, to keep the shape of the photo.
        file-width: u32,
        file-height: u32,
        /// Red, green and blue for each pixel, one byte each.
        pixels: list<u8>,
    }

    /// `path` is written as in an image of the article. The photo fills
    /// `width` and `height`, and what is too much is cut off.
    open: func(path: string, width: u32, height: u32) -> result<picture, media-error>;
}
```

A picture of 1200 by 630 pixels has 2.3 MB. Accent finds the file as it does for an image in Markdown, so it also works for shared photos, and turns photos that a phone has saved sideways.

**The cache is the hard part.** Accent looks for a finished picture before it calls the plugin, so it does not know yet which photos the plugin will ask for. Save the list of photos and their hashes with each picture. A finished picture counts only if all hashes are still right.

The time for reading the photo should not count as time of the plugin, as with other calls to the host.

## Open Questions

- Should Accent give the area that an author has marked as important, if it has something like that later?
- Is the same function right for fonts, see f025?
