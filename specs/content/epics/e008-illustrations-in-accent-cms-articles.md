---
title: "Illustrations in Accent CMS articles"
uid: 01a2c308-9b76-70e5-8a0a-9add0dd5815b
alias: e008
state: "proposed"
date: 2026-12-29
lead: "A plugin that paints pictures for articles, with the title and an uploaded photo."
related: ["f030", "f031", "f032", "f033", "f034", "f035", "e006", "e007", "0001", "0004", "e009"]
---

## Overview

An author writes an article and uploads a photo. Accent CMS shows a picture that is painted from both, in the article, in lists of articles, and when somebody shares the link. If the title changes, the picture changes.

This epic takes over phases 3 and 4 of E054 in the Accent repository, and adds text, photos and covers to it. 0004 compares the ways to get there.

## Three steps

| Step | What the author gets | Change in Accent |
| --- | --- | --- |
| 1. f030, f031 | A code block in the article becomes a picture, also over an uploaded photo | None |
| 2. f032 | The picture reacts to the photo: a calm place for the title, matching colors, brush strokes | Scaled photos for plugins |
| 3. f033, f034 | Covers for each article, for lists and shared links | Covers as media files |

The shortest way to a first picture in an article is f021, f022, f024, f025 and then f030, with a single style. Each step is useful without the next one. f032 and f033 are changes in Accent. They need a spec in its repository, with its own number, before the work starts.

## What the tests have shown

All tests are from 2026-12-29, with Accent 0.30.0-rc.9 and its limit of 64 MiB for each plugin.

- **A linked photo works without any change.** The plugin returns an SVG with `<image href="/content-media/…?w=1200&h=630&fit=cover">`. The link passed the filter of Accent, and `accent build` made the smaller photo and corrected the address for a site in a subfolder.
- **A photo that the plugin reads by itself goes wrong.** With access to files, the plugin can read the photo. But after the photo was replaced, the page still had the picture of the old one, because the cache of Accent does not know about the file.
- **Large photos do not fit.** A photo with 24 megapixels failed at 64 MiB and needed 80 MiB. One with 12 megapixels needed 42 MiB. If the host gives the photo in the size of the picture, 3 to 15 MiB are enough for any photo.
- **WebP is not smaller here.** Accent made a WebP file of 1.1 MB and a JPEG file of 0.2 MB from the same photo. Use JPEG for photos.

**What the tests have not shown:**

- The real library in the sandbox. The test had its own code for text and SVG
- `rayon` in the sandbox, which has no threads. The library uses it in `render.rs` and `picture.rs`
- How long Accent needs to load the finished plugin. The test plugin had 3.6 MB and took 0.5 s, without the parts that Accent adds
- `accent serve`, where many visitors ask at the same time. Only `accent build` was tested

## Fit with the direction of the project

0001 proposes a focus on repeatable pictures for print, and is not decided. Illustrations for web pages serve the part "repeatable", but not the part "print". If 0001 is accepted, its text should include them, or this epic should be declined.

## Questions for the owner

E054 left six questions open. The recommendations today:

| Question | Recommendation |
| --- | --- |
| Does the project follow the project it comes from? | No. It has its own direction and new libraries |
| Which names do the crates have? | `accent-paintr-core` for the core, `accent-paintr` for the desktop tool. The plugin is `accent-paintr` |
| Which word starts a code block? | `paintr`. It is the name of the project, and `paint` could be used by another plugin |
| Where do the paintings of a site come from? | From the plugin, or from a script in the article (e009). A site can keep a script as its own style, see f041 |
| Can colors differ a little from the desktop tool? | Yes, see f023 |
| Does Accent include the plugin? | No, it is in the hub. Styles are a matter of taste |

## Risks

- **A new part of the plugin interface has to stay for years.** So f032 and f033 come after f030 and f031, when it is known what is missing.
- **Text in a picture is invisible to search engines and screen readers.** Each picture needs a description, and the title also has to be in the page.
- **Fonts.** The font in the test has Latin letters only. A title in another script needs another font, see f025.
