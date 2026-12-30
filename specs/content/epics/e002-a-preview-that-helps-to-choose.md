---
title: "A preview that helps to choose"
uid: 01a2bf4e-2299-7653-a620-3776c439f537
alias: e002
state: "done"
date: 2026-12-29
lead: "Find a picture you like in the window, and keep it."
related: ["f001", "f002", "f003", "f004", "f042"]
---

## Overview

The preview is where people look for a good seed. Today it has two keys and shows no information.

## Problem

- R picks a random seed and does not show it, so a picture you like is lost.
- The window cannot save.
- The window has a fixed size and can be larger than the screen.

## Target

A person can step through seeds, see which one is on screen, and save it without leaving the window.

## Risks

- Window code depends on old versions of winit and glutin, see e004. Work done here may have to be adapted.
