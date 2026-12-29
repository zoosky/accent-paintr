---
title: "Accent makes covers for articles"
uid: 01a2c308-b567-72a8-9372-50275cf211f9
alias: f033
state: "proposed"
priority: "medium"
complexity: "high"
epic: "e008"
date: 2026-12-29
lead: "A change in Accent: each article gets a cover from its title."
dependencies: ["f023", "f029", "f032"]
acceptance:
  - text: "One setting gives all articles of a section a cover"
    done: false
  - text: "A cover changes when the title, the photo or the recipe changes, and only then"
    done: false
  - text: "The cover is in the page, in lists, in the feed and in the preview of shared links"
    done: false
  - text: "An image that the author has set always wins"
    done: false
  - text: "A static site has the same files as `accent serve`"
    done: false
  - text: "If the plugin fails, the page is shown without a cover, and `accent build` says why"
    done: false
file_refs: []
related: ["f030", "d004"]
---

## Overview

**This is a change in the repository of Accent.** It needs a spec there before the work starts. Its research paper R087 already plans pictures for shared links as a second phase, and this could be the way to do it.

```yaml
title: The quiet hours before a storm
cover:
  style: strokes
  photo: storm.jpg
```

With a default for a section, an article needs nothing at all. It gets a cover from its title.

## Motivation

An SVG in an article does not reach lists, feeds and shared links. Those need the address of an image file. Most articles have no image for this today, because somebody would have to make it.

This is also the only way in which the picture always has the current title.

## Scope

In scope:

- A new kind of plugin that returns the bytes of an image
- The address of the cover for themes, and as the image for shared links
- The size for shared links, 1200 by 630, and one more size that the theme sets

Out of scope:

- A picture for each language if the title is the same

## Design

A proposal for the interface:

```wit
/// Paints the cover of a page.
interface cover {
    record request {
        /// The recipe from the page, or from the default of its section.
        recipe: string,
        title: string,
        lead: option<string>,
        language: string,
        width: u32,
        height: u32,
    }

    record image {
        /// A JPEG or PNG file.
        data: list<u8>,
        /// For readers who cannot see the picture.
        description: string,
    }

    render: func(input: request) -> result<image, string>;
}
```

Accent saves the file with the hash of all inputs in its name, such as `/content-media/storm/cover-3f9a2c.jpg`. A new cover has a new address, so no browser or social network shows the old one.

The plugin gets its own time limit. The 50 ms for most plugin calls are not enough, because a JPEG took 120 to 190 ms. The first call for a cover should not hold up the page: `accent build` paints before it writes, and `accent serve` paints when somebody asks for the file.

A site with 1000 articles needs about 3 minutes for its first build, if one cover after the other takes 190 ms. Paint several at the same time, and keep the finished ones between builds.

## Open Questions

- Should covers be in Git? They can be painted again, but only with the same version of the plugin.
- Which part of a page may use the cover without a change of the theme?
