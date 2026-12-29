---
title: Glossary
template: glossary-index
menu:
  visible: true
  order: 6
---

The glossary fixes one name per concept, so specs, tests and code all use the same word.

Each term is its own page in the `terms/` folder, validated by the `glossary` document model: the page title is the **Term**, the `definition` field is the **Definition**, and the `avoid` field lists the synonyms to avoid. The cards above are built from those pages.

## How to add a term

Create `content/glossary/terms/gNNN-<term-in-kebab-case>.md`, with the next free id:

```markdown
---
title: Shader
definition: A GLSL program that decides the color of each pixel inside a Path.
avoid: [Material]
related: [g011-path]
---

Optional notes that do not fit the definition.
```

- **Term (`title`)**: the preferred name, singular. One page per concept; never define a term twice.
- **`definition`** (required): one or two sentences that tell this concept apart from its neighbours. It never uses a word of any Avoid list.
- **`avoid`** (optional): synonyms that must not be used for this concept. List a word only when it would be ambiguous or misleading. Never list a word the specs need in another sense.
- **`related`** (optional): file names, without `.md`, of terms a reader should also know, for example `g001-painting`. The id of a term never changes and is never reused.
- **Notes**: no references to the other specs. A term stays true when those pages change; links to other terms and to public sources are fine.

Leave out generic words such as system, data or user interface.
