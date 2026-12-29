---
title: "Current dependencies"
uid: 01a2bf4e-22ad-71e7-9d79-8903c5cef9a6
alias: e004
state: "in_progress"
date: 2026-12-29
lead: "Replace libraries that are deprecated or far behind."
related: ["f009", "f010", "f011", "0003"]
---

## Overview

`cargo audit` reports 1 vulnerability and 14 warnings. Several libraries are years behind their current versions.

## Problem

- `failure` is deprecated, and `structopt` is in maintenance mode.
- `noise` 0.6 pulls in `image` 0.18, which has a known vulnerability (RUSTSEC-2019-0014).
- `glium`, `glutin` and `winit` are several versions behind, and `block`, a dependency on macOS, will be rejected by a future Rust version.

## Target

`cargo audit` reports no vulnerabilities, and the window and graphics libraries are maintained versions.

Every library is maintained. If there is no maintained one, its code moves into this repository and is maintained here.

## Risks

- New versions of `rand` and `noise` can give other numbers for the same seed, which changes every picture.
- Several of these types are part of the public API, so paintings have to be adapted.
