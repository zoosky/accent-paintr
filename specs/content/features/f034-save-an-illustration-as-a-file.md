---
title: "Save an illustration as a file"
uid: 01a2c308-b57e-745a-b2f0-3698d63c01ce
alias: f034
state: "proposed"
priority: "low"
complexity: "medium"
epic: "e008"
date: 2026-12-29
lead: "Turn a recipe into an image file of the article, from the editor or with an agent."
dependencies: ["f023", "f029", "f032"]
acceptance:
  - text: "An editor or an agent can ask for an illustration of an article and see it before it is saved"
    done: false
  - text: "The saved image is a normal file of the article, with its recipe inside"
    done: false
  - text: "The image is set for the article only if the caller asks for it"
    done: false
  - text: "Nobody can save more than their rights allow"
    done: false
  - text: "The article keeps its image if the plugin is removed"
    done: false
file_refs: []
related: ["f007", "f033"]
---

## Overview

A tool of the plugin that paints a picture once and adds it to the article as a file. Accent offers such tools to its content agent, to other agents over MCP, and on the command line.

## Motivation

Some pictures should never change again, for example in a newsletter that was sent. An agent can also try ten seeds and offer the best three, which a code block cannot do.

## Scope

In scope:

- `render_illustration`, which only shows a picture
- `create_illustration`, which saves it

Out of scope:

- A window for sliders in the editor. If this feature is used a lot, that is the next step

## Design

Accent has what is needed: a tool returns the changes as a list, and Accent runs them with the rights of the person. `add_media` adds a file, and `update_frontmatter` sets it as the image of the article. Two rules shape the design:

- `add_media` has to be the last change, and it refuses a name that exists. So each picture gets its seed in its name
- A tool has the 50 ms of most plugin calls. A JPEG needs more, so tools need a time limit of their own, or the owner of the site raises `plugins.render_budget_ms` for all plugins

## Open Questions

- Does Accent accept an article that names an image which is only added in the next step? This is not tested.
- How does the result of a tool show a picture? Accent shows only text in the chat, and sends only text to the model. f039 and f040 change that.
