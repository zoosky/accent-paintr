---
title: "Video and GIF export"
uid: 01a2bf4e-23ee-739d-8575-cd21d9e29485
alias: f019
state: "done"
priority: "low"
complexity: "medium"
epic: "e005"
date: 2026-12-29
lead: "One command for a finished animation."
dependencies: []
acceptance:
  - text: "120 frames at 24 per second give a video of 5 seconds"
    done: true
  - text: "A missing ffmpeg gives a clear message"
    done: true
file_refs: ["src/video.rs", "src/render.rs"]
related: []
---

## Overview

`--format mp4` or `gif` saves the frames as one file.

## Motivation

The guide explains how to join the frames with ffmpeg. OPENRNDR writes videos directly.

## Scope

In scope:

- MP4 through an installed ffmpeg
- GIF

Out of scope:

- Including ffmpeg in accent-paintr

## Design

Send the frames to ffmpeg without saving them. If ffmpeg is missing, say how to install it.

GIF files need no ffmpeg, because a small Rust library writes them.
