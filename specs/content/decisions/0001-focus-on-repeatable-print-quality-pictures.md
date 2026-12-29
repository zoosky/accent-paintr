---
title: "Focus on repeatable, print-quality pictures"
uid: 01a2bf4e-2402-719f-890a-3ee99a734225
alias: '0001'
state: "proposed"
date: 2026-12-29
lead: "Which gaps to close, and which to leave to other tools."
related: ["e002", "e003", "e005"]
---

<!-- MADR 4: https://github.com/adr/madr/releases/tag/4.0.0
     The `state` field carries the MADR `status`. -->

## Context and Problem Statement

accent-paintr lacks many features that other tools have. Some fit its strengths, others would turn it into a general toolkit. Which direction should new features take?

## Decision Drivers

- One maintainer
- The strengths today: seeds, shaders for each path, export at any scale
- The offer of other tools: nannou covers audio, MIDI and more, vsketch and whiskers cover plotters

## Considered Options

1. Focus on still pictures for print
2. Grow into a general toolkit
3. Only maintain what exists

## Decision Outcome

Proposed option: "Focus on still pictures for print", because it builds on what already works well, and few of the compared tools combine seeds, shaders and print export. This is a recommendation; the decision is still open.

### Consequences

- Good, because the order of work is clear: correct files, then the preview, then print
- Good, because features such as audio and MIDI can be declined with a reason
- Bad, because people who make interactive or live work will need another tool

### Confirmation

New features name the part of this focus that they serve.

## Pros and Cons of the Options

### Focus on still pictures for print

- Good, because each step improves the main use
- Neutral, because animation stays possible but is not the priority

### Grow into a general toolkit

- Good, because it reaches more people
- Bad, because nannou already does this with more people

### Only maintain what exists

- Good, because it is the least work
- Bad, because old dependencies will break in time
