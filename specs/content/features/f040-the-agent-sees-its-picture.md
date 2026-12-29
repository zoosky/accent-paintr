---
title: "The agent sees its picture"
uid: 01a2c3b3-2b5e-7785-a346-8335c482f760
alias: f040
state: "proposed"
priority: "low"
complexity: "medium"
epic: "e009"
date: 2026-12-29
lead: "A change in Accent: the model gets the picture, and can judge it."
dependencies: ["f023", "f038"]
acceptance:
  - text: "A model that understands pictures gets the painted picture as an image"
    done: false
  - text: "A model without this ability works as before, with the facts of f038"
    done: false
  - text: "The owner of the site can switch it off"
    done: false
  - text: "A comparison with 20 articles shows if the pictures get better, and what it costs"
    done: false
file_refs: []
related: ["f038", "f039"]
---

## Overview

**This is a change in the repository of Accent**, and it needs a spec there. The result of a tool can have an image, and Accent sends it to the model.

## Motivation

The facts of f038 say that a title has enough contrast. They do not say that a boat looks like a shoe. A model that sees the picture can correct that before the author has to.

## Scope

In scope:

- Images in the results of tools, for the services that allow it
- A small picture, about 600 pixels wide

Out of scope:

- Photos of the site, unless the owner allows it. They would leave the server

## Design

Accent sends only text to a model today. This needs a new kind of content in the messages, in both connections to models, and in the log of a session.

Measure first. Paint 20 articles with and without this step, and let a person choose the better one without knowing which is which. If the difference is small, decline this feature.
