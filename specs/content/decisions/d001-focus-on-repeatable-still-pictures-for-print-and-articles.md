---
title: "Focus on repeatable still pictures, for print and articles"
uid: 01a2bf4e-2402-719f-890a-3ee99a734225
alias: 'd001'
state: "accepted"
date: 2026-12-29
lead: "Which gaps to close, and which to leave to other tools."
related: ["e002", "e003", "e005", "e006", "e007", "e008", "e009"]
---

<!-- MADR 4: https://github.com/adr/madr/releases/tag/4.0.0
     The `state` field carries the MADR `status`. -->

## Context and Problem Statement

accent-paintr lacks many features that other tools have. Some fit its strengths, others would turn it into a general toolkit. Which direction should new features take?

## Decision Drivers

- One maintainer
- The strengths today: seeds, shaders for each path, export at any scale
- The wish for pictures in the articles of Accent CMS, painted from a title and a photo
- The offer of other tools: nannou covers audio, MIDI and more, vsketch and whiskers cover plotters

## Considered Options

1. Focus on repeatable still pictures, for print and articles
2. Focus on still pictures for print only
3. Grow into a general toolkit
4. Only maintain what exists

## Decision Outcome

Chosen option: "Focus on repeatable still pictures, for print and articles", because it builds on what already works well: the same seed gives the same picture, on paper and on a page. Few of the compared tools combine seeds, shaders and print export.

### Consequences

- Good, because one core serves the desktop tool and the plugin for Accent CMS
- Good, because features such as audio and MIDI can be declined with a reason
- Bad, because the core also has to work without a graphics card, and pictures in articles have no shaders
- Bad, because people who make interactive or live work will need another tool

### Confirmation

New features name the part of this focus that they serve: repeatable pictures, print, or articles.

## Pros and Cons of the Options

### Focus on repeatable still pictures, for print and articles

- Good, because seeds, text, photos and SVG are useful for both
- Neutral, because animation stays possible but is not the priority
- Bad, because one maintainer has two outputs to look after

### Focus on still pictures for print only

- Good, because each step improves the main use
- Bad, because the illustrations for Accent CMS (e006 to e009) would need another project

### Grow into a general toolkit

- Good, because it reaches more people
- Bad, because nannou already does this with more people

### Only maintain what exists

- Good, because it is the least work
- Bad, because old dependencies will break in time
