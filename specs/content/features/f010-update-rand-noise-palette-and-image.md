---
title: "Update rand, noise, palette and image"
uid: 01a2bf4e-2395-727b-b20d-7692ceef0c1e
alias: f010
state: "done"
priority: "high"
complexity: "high"
epic: "e004"
date: 2026-12-29
lead: "Current versions, with a plan for pictures that change."
dependencies: []
acceptance:
  - text: "cargo audit reports no vulnerability"
    done: true
  - text: "The random number generator is fixed by name"
    done: true
  - text: "The release notes say that seeds give other pictures, if they do"
    done: true
  - text: "The gallery images match their examples"
    done: true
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

The generator is now `ChaCha20Rng` from `rand_chacha`. The old `StdRng` used the same algorithm, so numbers with decimals stay the same for every seed. Whole numbers and noise differ, so existing seeds change once for paintings that use them. A test keeps the numbers from changing unnoticed.

Four gallery pictures changed: Anemone, Strata, Boulevard and Downpour. `cargo audit` reports no vulnerability. Its three warnings come from the window libraries, see f011.

Paintings have to be adapted:

- `StdRng` is now `ChaCha20Rng`
- `rng.gen_range(a, b)` is now `rng.random_range(a..b)`, `gen_bool` is `random_bool`, and `gen` is `random`
- `Fbm::new().set_seed(n)` is now `Fbm::<Perlin>::new(n)`
- `Srgb` in the prelude is now the color, and `hsv.into_rgb()` is `LinSrgb::from_color(hsv)`

`Hsv`, `Hsl` and `Hwb` in the prelude hold linear light, as before. The types of the same name in `palette` use sRGB, and `set_color` does not take them.
