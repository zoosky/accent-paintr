---
title: "Release the plugin with a guide"
uid: 01a2c308-b597-7202-90df-2db510545eb8
alias: f035
state: "done"
priority: "medium"
complexity: "medium"
epic: "e008"
date: 2026-12-29
lead: "Offer the plugin in the hub of Accent, with a page that shows each style."
dependencies: ["f029", "f030", "f031"]
acceptance:
  - text: "A tag makes a release with the plugin, its settings and a checksum"
    done: true
  - text: "`accent plugin` installs it from the hub"
    done: true
  - text: "A page shows each style with its recipe, painted by the plugin itself"
    done: true
  - text: "The guide says what the plugin cannot do"
    done: true
  - text: "The guide shows the two ways to an own style: a script (f036) or a plugin in Rust"
    done: true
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

## Results

The first release is public: `plugin-v0.1.0`, from 2026-12-31. The hub has had it since 2027-01-01, from [pull request 19](https://github.com/AccentCMS/hub-registry/pull/19) of its repository. `accent plugin install accent-paintr` was tested in a copy of the test site. It compared the checksum, and the plugin painted all pictures of the styles.

- **Files of a release:** `plugin/pack.sh` makes the archive, its checksum and the entry for the hub. The archive has 0.9 MB. The workflow Release makes them for a tag such as `plugin-v0.1.0`.
- **Licenses:** the archive has the licenses of the font and of each library in `assets/licenses.txt`. The script stops if a library has no license file.
- **Guide:** the chapter "Accent CMS" shows the seven styles and a photo. The plugin paints them when the site is built, and the workflow counts the pictures. The page has 0.9 MB, and 0.3 MB after compression.
- **Template:** `plugin/template` is a plugin with one own style. `plugin/tests/release.sh` builds a copy of it, and installs the archive in a new site.

The release `plugin-v0.2.0`, from 2027-01-01, is the first one with scripts (f036, f037). Its archive has 1.4 MB. The hub has it from [pull request 20](https://github.com/AccentCMS/hub-registry/pull/20). Tests installed it in a new site and updated a site with version 0.1.0. Both sites painted the scripts.

The documentation of Accent has the chapter "Pictures with accent-paintr" since 2027-01-01, from pull request 2802 of its repository. Accent publishes it with its next documentation.

## Open Questions

- Which trust tier does the plugin get? It starts as `community`. The maintainers of the hub give `verified` after a review.
