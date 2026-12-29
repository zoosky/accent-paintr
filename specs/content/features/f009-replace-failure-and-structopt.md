---
title: "Replace failure and structopt"
uid: 01a2bf4e-238c-73f4-88ff-fa26ef4c41a0
alias: f009
state: "proposed"
priority: "high"
complexity: "medium"
epic: "e004"
date: 2026-12-29
lead: "Move error handling and the command line to maintained libraries."
dependencies: []
acceptance:
  - text: "failure and structopt are gone from Cargo.toml"
    done: false
  - text: "All options work as before"
    done: false
  - text: "The help text in the guide matches"
    done: false
file_refs: ["Cargo.toml", "src/lib.rs"]
related: ["b009", "b011"]
---

## Overview

Use the error types of the standard library, or a small maintained crate, and `clap` with derive.

## Motivation

`failure` is deprecated and has a known soundness problem (RUSTSEC-2019-0036). `structopt` is in maintenance mode and became part of `clap`.

## Scope

In scope:

- `Result` and all errors in `src/`
- `Options` and `World`
- Examples, guide and help text

Out of scope:

- New options

## Design

`accent_paintr::Result` and `Options` are public. Keep their names, so that most paintings only need a new build.
