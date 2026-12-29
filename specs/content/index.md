---
title: accent-paintr specs
template: docs
# The tracker model gives the page the Live counts of all sections.
model: tracker
menu:
  visible: false
  order: 1
---

What is planned, decided and broken in accent-paintr. Write the spec first,
then build from it. Each spec is one Markdown page with
frontmatter that a document model checks. People and agents read the same
pages, and `accent validate` tells both when a page breaks its model.

| Section | Holds | File name |
| --- | --- | --- |
| [Decisions](/decisions) | Architectural Decision Records (MADR 4) | `NNNN-slug.md` |
| [Epics](/epics) | Work streams that group features | `eNNN-slug.md` |
| [Features](/features) | Work items with acceptance criteria | `fNNN-slug.md` |
| [Bugs](/bugs) | Defects and their fix status | `bNNN-slug.md` |
| [Glossary](/glossary) | One name for each concept | `gNNN-term.md` |

Create a page with `accent new`, which gives it the next free number, for
example `accent new bug "Short title" --path content/bugs`. The tables and
counts of the section indexes come from the frontmatter of the pages.

The first specs come from a code review in December 2026.

## Status of the specs

Counted from the `state` field of each spec when the page renders.

{% spec-summary rows=[{model: "feature", title: "Features", href: "/features"}, {model: "epic", title: "Epics", href: "/epics"}, {model: "bug", title: "Bugs", href: "/bugs"}, {model: "decision", title: "Decisions", href: "/decisions"}] /%}
