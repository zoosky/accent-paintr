---
title: "Correct pictures and reliable runs"
uid: 01a2bf4e-228f-7794-b255-ebabaaa4787d
alias: e001
state: "done"
date: 2026-12-29
lead: "Fix the 12 bugs from the code review of December 2026."
related: ["b001", "b002", "b003", "b004", "b005", "b006", "b007", "b008", "b009", "b010", "b011", "b012", "b013", "d002"]
---

## Overview

The review found pictures that are saved wrong, shapes that are calculated wrong, and command line behavior that surprises. This epic fixes them, each with a test.

## Problem

- Dark tones, transparency and the default line width come out wrong in saved files.
- Some geometry helpers return wrong results.
- `-h` starts a painting, and an export without `--frames` never ends.
- Bad input ends the program with a panic.
- Some paintings never finish at print size (b013, found while working on f004).

## Target

A saved picture matches the preview and the values in the code. Every bug has a test that fails without its fix.

## Risks

- Pictures change slightly for existing seeds. The gallery images were painted again.
- Paintings that rely on the paint staying need `--keep-paint` now, see d002.
