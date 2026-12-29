---
title: "Clear the picture before each frame"
uid: 01a2bf4e-240c-73c3-9850-0a52763be57f
alias: 'd002'
state: "accepted"
date: 2026-12-29
lead: "Whether paint stays when a frame does not cover it."
related: ["b004", "e001"]
---

<!-- MADR 4: https://github.com/adr/madr/releases/tag/4.0.0
     The `state` field carries the MADR `status`. -->

## Context and Problem Statement

Paint from the last frame stays visible unless the painting covers it, see b004. The guide says the opposite. Some paintings may use this to build up a picture over many frames. What should happen?

## Decision Drivers

- What people expect after reading the guide
- Paintings that build up over time
- Frames that can be painted again on their own

## Considered Options

1. Clear by default, with an option to keep the paint
2. Always keep the paint and correct the guide
3. Always clear

## Decision Outcome

Chosen option: "Clear by default, with an option to keep the paint", because it matches the guide, and paintings that build up need only one setting.

### Consequences

- Good, because each frame depends only on the painting and the seed
- Good, because brainstorm pictures no longer mix
- Bad, because existing paintings that rely on the paint staying need the new setting

### Confirmation

The option is `--keep-paint`, or `keep_paint` in `Options`. A test paints half transparent white in several frames, with and without the setting.

## Pros and Cons of the Options

### Clear by default, with an option to keep the paint

- Good, because the default is what people expect
- Bad, because it adds a setting

### Always keep the paint and correct the guide

- Good, because no painting changes
- Bad, because seeds still mix, unless the change of seed clears

### Always clear

- Good, because it is the simplest rule
- Bad, because pictures can no longer build up over time
