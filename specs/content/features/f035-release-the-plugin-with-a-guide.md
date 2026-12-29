---
title: "Release the plugin with a guide"
uid: 01a2c308-b597-7202-90df-2db510545eb8
alias: f035
state: "proposed"
priority: "medium"
complexity: "medium"
epic: "e008"
date: 2026-12-29
lead: "Offer the plugin in the hub of Accent, with a page that shows each style."
dependencies: ["f029", "f030", "f031"]
acceptance:
  - text: "A tag makes a release with the plugin, its settings and a checksum"
    done: false
  - text: "`accent plugin` installs it from the hub"
    done: false
  - text: "A page shows each style with its recipe, painted by the plugin itself"
    done: false
  - text: "The guide says what the plugin cannot do"
    done: false
  - text: "The guide shows the two ways to an own style: a script (f041) or a plugin in Rust"
    done: false
file_refs: []
related: ["f030", "f031", "f033"]
---

## Overview

The release after f030 and f031. f032 to f034 get their own releases later.

## Motivation

Authors install a plugin only if they can see what they get.

## Scope

In scope:

- The files for the hub, made with `accent package`
- A chapter in the guide of accent-paintr, and one in the documentation of Accent
- A template for a plugin with own styles in Rust, for sites that need more than a script

Out of scope:

- Including the plugin in Accent

## Design

The guide of accent-paintr is an Accent site itself, so its page can use the plugin. Each release then tests it.

The page has to name the limits: no shaders, no animation, slightly different colors from the desktop tool, Latin letters only, and that the title in the picture does not replace the title of the page.

## Open Questions

- The guide is not online, because GitHub Pages is off for this repository. Where should the page be?
- The plugin contains fonts. Their license file has to be in the release.
