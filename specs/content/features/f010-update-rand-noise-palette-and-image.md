---
title: "Update rand, noise, palette and image"
uid: 01a2bf4e-2395-727b-b20d-7692ceef0c1e
alias: f010
state: "proposed"
priority: "high"
complexity: "high"
epic: "e004"
date: 2026-12-29
lead: "Current versions, with a plan for pictures that change."
dependencies: []
acceptance:
  - text: "cargo audit reports no vulnerability"
    done: false
  - text: "The random number generator is fixed by name"
    done: false
  - text: "The release notes say that seeds give other pictures, if they do"
    done: false
  - text: "The gallery images match their examples"
    done: false
file_refs: ["Cargo.toml", "src/lib.rs"]
related: ["f006", "f007"]
---

## Overview

Update the libraries for random numbers, noise, colors and image files.

## Motivation

`noise` 0.6 brings the only reported vulnerability, through `image` 0.18. Many warnings come from this group.

## Scope

In scope:

- `rand` 0.10, `noise` 0.9, `palette` 0.7 and `image` 0.25, or newer
- Gallery pictures and examples

Out of scope:

- Changes to the prelude that are not needed for the update

## Design

`StdRng` does not promise the same numbers across versions, so the same seed may give another picture. Consider a generator with a fixed algorithm, such as ChaCha, so that seeds stay valid from then on. Update one library at a time and compare the gallery.

## Open Questions

- Is it acceptable that existing seeds change once?
