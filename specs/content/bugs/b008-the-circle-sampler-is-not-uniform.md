---
title: "The circle sampler is not uniform"
uid: 01a2bf4e-2308-75d9-a360-2b0dc5e2285c
alias: b008
state: "open"
priority: "medium"
affects: "All"
epic: "e001"
date: 2026-12-29
lead: "Points from uniform_circle_sampler gather around the center."
file_refs: ["src/forms/ellipse.rs"]
related: []
---

## Symptom

Random points in a circle are much denser in the middle.

## Steps to Reproduce

1. Take 100,000 points from `uniform_circle_sampler` for a circle of radius 1.
2. Count the points closer to the center than 0.5.

**Expected:** 25 percent.

**Actual:** 50 percent.

## Cause

The distance from the center is drawn evenly between 0 and 1. The area grows with the square of the distance.

## Fix

Use the square root of the random number. This changes pictures that use the sampler, so mention it in the release notes.
