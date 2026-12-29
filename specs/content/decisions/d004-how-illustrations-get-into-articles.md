---
title: "How illustrations get into articles"
uid: 01a2c308-b5ab-72c3-afb5-536cfb78e34b
alias: 'd004'
state: "proposed"
date: 2026-12-29
lead: "One recipe, shown live as SVG in the article and saved by Accent as a JPEG for covers."
epic: "e008"
related: ["e008", "f030", "f031", "f032", "f033", "f034", "d001"]
---

<!-- MADR 4: https://github.com/adr/madr/releases/tag/4.0.0
     The `state` field carries the MADR `status`. -->

## Context and Problem Statement

A plugin of Accent CMS should paint pictures for articles, with the title and an uploaded photo. The same picture is needed inside the article, at the top of the page, in lists of articles, and as the preview of a shared link. Which way does the picture take?

The owner has said that the plugin interface of Accent can change for this.

## Decision Drivers

- A shared link and a list need the address of an image file. An SVG inside of a page has none
- The picture has to change with the title and the photo, without a person who thinks of it
- Plugins have 64 MiB of memory, and photos can be larger than that
- The rights of a plugin should stay small
- A static site has no server that could paint

## Considered Options

1. Only a code block that becomes an SVG in the article
2. A code block, and covers that Accent asks the plugin for and saves as media files
3. The plugin reads and writes the files of the site by itself
4. Paint in the browser of the reader

## Decision Outcome

Proposed option: "A code block, and covers that Accent asks the plugin for". The code block works with Accent as it is, so it can be released first. Covers need a new part of the plugin interface, but only they reach lists and shared links.

Both use the same recipe, see f024. An author can start with a code block and turn it into a cover without learning anything new.

Two changes in Accent are enough:

- **Scaled photos** (f032). The plugin asks for a photo in the size it needs. Accent reads the file, and notes in its cache which photo was used.
- **Covers** (f033). Accent gives the plugin the title and the recipe, and saves the picture that it returns.

### Consequences

- Good, because step 1 needs no new version of Accent
- Good, because the plugin gets one photo at a time, and never the files of the site
- Good, because a static site gets the same pictures
- Bad, because the plugin interface grows by two parts that have to stay
- Bad, because the plugin needs two ways to draw a picture: SVG and pixels

### Confirmation

Replace a photo and change a title: the picture changes in the article, in the list and in the shared link, without a person who clears a cache.

## Pros and Cons of the Options

### Only a code block that becomes an SVG

- Good, because it needs no change in Accent
- Good, because the picture is sharp in each size. With a linked photo, the test had 16 kB
- Bad, because lists and shared links get no picture
- Bad, because brush strokes made 420 kB of SVG inside of the page

### A code block, and covers as media files

- Good, because it covers all four places
- Good, because Accent keeps control over files, sizes and addresses
- Bad, because it is the most work

### The plugin reads and writes the files by itself

- Good, because plugins can have access to files today
- Bad, because a replaced photo keeps the old picture. A test has shown this
- Bad, because Accent refuses access to files on servers that only publish
- Bad, because the plugin can then read all content of the site

### Paint in the browser of the reader

- Good, because shaders and animation would work
- Bad, because lists, shared links and feeds get no picture
- Bad, because each reader pays with loading time

## More Information

Measurements are in e007 and e008. d005 is about the form in which an agent writes a picture. Shaders in the browser were phase 6 of E054. They can come later as an addition to a cover.
