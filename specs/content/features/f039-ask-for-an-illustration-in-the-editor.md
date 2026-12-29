---
title: "Ask for an illustration in the editor"
uid: 01a2c3b3-2b36-71f9-a618-59ca874399b4
alias: f039
state: "proposed"
priority: "high"
complexity: "high"
epic: "e009"
date: 2026-12-29
lead: "A change in Accent: from a sentence to a picture in the article."
dependencies: ["f038"]
acceptance:
  - text: "An author writes a wish in the chat and sees the picture before it is saved"
    done: false
  - text: "The author can accept, refuse, or ask for a change in words"
    done: false
  - text: "Up to three proposals are next to each other"
    done: false
  - text: "A change only touches the code block of the picture, not the rest of the article"
    done: false
  - text: "No picture in the chat loads anything from another server"
    done: false
  - text: "Undo brings the article back"
    done: false
  - text: "Without an agent, the author can still edit the block and see the picture"
    done: false
file_refs: []
related: ["f034", "f038"]
---

## Overview

**This is a change in the repository of Accent.** It needs a spec there before the work starts. Its features f494 (check a change in the editor) and its research paper R116 (the agent in the editor) already go in this direction.

1. The author has an article open, and writes: "Paint a harbor in the fog for this article"
2. The agent reads the article and the guide from f038, writes a script and checks it
3. The chat shows the picture, with **Accept**, **Change** and **Another one**
4. The author writes "less blue", and gets the next version
5. **Accept** puts the code block at the place of the cursor, or uses it as the cover (f033)

## Motivation

With f036 to f038, an agent can already do the work. But the author sees a change of 40 lines of code and has to accept it without the picture. That is not a way to choose a picture.

## Scope

In scope:

- A picture in the question that the chat asks before a change
- A button **Illustrate** in the editor, which starts the chat with a good first question
- Several proposals. Another seed costs no call to the model, so **Another one** is quick and free

Out of scope:

- An editor with a mouse for shapes

## Design

**What Accent needs:**

| Change | Why |
| --- | --- |
| The question before a change can have a picture | Today it is text only. R132 leaves this for a later spec |
| A tool that changes one code block | Today `update_body` replaces the whole article. R132 plans this as `update_diagram` |
| The place of the cursor goes to the agent | Today the chat knows the page, but not the place |

**Safety.** Accent does not show pictures in the answers of the agent, because an address of a picture can carry text of the site to another server. That rule is right and stays. Here the picture does not come from the model: Accent runs the plugin and gets an SVG. That SVG may only link to photos of the same site, and Accent has to check that itself. The filter for code blocks is not enough, because it lets addresses of other servers through.

**The agent has read the article**, and the article can have text that tries to steer it. The worst result is an ugly picture, because a script has no access to anything. The author still has to accept it.

## Open Questions

- Should the chat run the script while the agent writes it? It looks good, but costs work for each step.
- Which rights does an author need? The block is part of the article, so the right to edit it should be enough.
