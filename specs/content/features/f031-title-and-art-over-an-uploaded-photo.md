---
title: "Title and art over an uploaded photo"
uid: 01a2c308-b540-75de-a0eb-844b4969f17e
alias: f031
state: "done"
priority: "high"
complexity: "medium"
epic: "e008"
date: 2026-12-29
lead: "Paint over a photo of the article without reading it."
dependencies: ["f027", "f030"]
acceptance:
  - text: "`photo: storm.jpg` finds the photo next to the article"
    done: true
  - text: "The photo has the size of the picture in `accent build`, not the size of the upload"
    done: true
  - text: "It works on a site in a subfolder, with folders that have a number, and in several languages"
    done: true
  - text: "A replaced photo is shown after the next build, without clearing the cache of Accent"
    done: true
  - text: "Only photos of the site work, no address of another server"
    done: true
  - text: "The title is readable on a white and on a black photo"
    done: true
file_refs: []
related: ["f026", "f032"]
---

## Overview

````markdown
```paintr
style: rings
title: The quiet hours before a storm
photo: storm.jpg
place: top-left
colors: soft
```
````

The plugin paints the title, the art and a shade. The photo itself is only a link in the SVG, and the browser of the reader loads it.

## Motivation

This gives the main result, a title over an uploaded photo, without any change in Accent. The SVG had 16 kB in the test, or 6 kB compressed.

It also avoids the three problems of reading the photo, see e008: the memory, the old picture in the cache, and access to files.

## Scope

In scope:

- The link, with the size, the crop and JPEG as the format
- Looks from f027, as SVG filters. The parameter `colors` selects them
- The place of the title as a parameter

Out of scope:

- Everything that needs the pixels: a calm place, colors of the photo and strokes. That is f032

## Design

The link is `/content-media/<page>/<photo>?w=1200&h=630&fit=cover&fmt=jpeg`. Accent makes the smaller file, also for a static site. The test did this with a site in a subfolder. The address of the page comes from the host as `page-path`. Folders with a number and other languages are not tested yet.

JPEG, because the WebP file of Accent was 5 times as large.

The plugin cannot know if the photo exists. A missing one is a warning of `accent build`, and an empty area in the page.

## Results

`rings`, `blocks` and `layers` show a photo in Accent. `field`, `strokes`, `print` and `network` need the pixels of the photo, thus they show an error until f032.

- **Address:** Accent uses the folder of the file for the address of a photo, but the plugin only knows the address of the page. On a translated page, these are different. Thus the site lists its other languages in the settings of the plugin. A recipe can also use a full address, such as `/content-media/trips/storm.jpg`.
- **Tests:** `plugin/tests/run.sh` tests a site in a subfolder, folders with a number, two languages, and file names with a space, an umlaut, `&` and `#`.
- **Size:** the longest side of a photo has a maximum of 2,000 pixels.
- **Other servers:** the plugin refuses each address that does not start with `/media/` or `/content-media/`.

These limits are in Accent 0.30.0-rc.9, and not in the plugin:

- After a photo is replaced, only `accent build --clean` makes it new. This is the same for a usual image with a size in its address. B785 and B786 in the repository of Accent repair this for the next version. Thus one point of the acceptance stays open until then. We did not test that version.
- For a page that is a file, such as `storm.md`, the two commands use different addresses for the photos beside it. Thus an article with photos has to be a folder.
- Accent does not publish photos from a folder below the page.
- Accent does not turn a photo that a phone stored on its side. B777 in the repository of Accent repairs this for the next version.
- A photo with transparent parts gets black parts, because the smaller photo is a JPEG file.
- Two photos with the same name and different types, such as `storm.jpg` and `storm.png`, give the same file in `accent build`.

The plugin also does not know the folder of a page that sets its own address with `url` or `permalinks`. Then the recipe needs the full address of the photo. A new value from Accent with the folder of the page can remove this limit, and also the setting for the languages.

Tests on 2027-01-01 with Accent 0.30.0-rc.10 show that most of these limits are gone:

- After a photo is replaced, `accent build` makes it new without `--clean`.
- Accent turns a photo that a phone stored on its side.
- Transparent parts are white.
- `storm.jpg` and `storm.png` give two files.
- For a page such as `storm.md`, or a page with its own `url`, `accent build` finds the photo. `accent serve` does not find it with version 0.2.0 of the plugin, which uses the address of the page.

Accent 0.30.0-rc.10 also gives the plugin the folder of the page, as the value `media-folder`. Version 0.2.1 of the plugin uses it. Then `accent build` and `accent serve` find the photo for these pages too, and the site does not have to list its languages. For Accent 0.30.0-rc.9, the plugin still uses the address of the page.

## Open Questions

- Each reader gets the same size of the photo, because an SVG in a page cannot offer more than one. Is one size enough? f033 does not have this problem.
