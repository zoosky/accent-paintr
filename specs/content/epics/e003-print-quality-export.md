---
title: "Print-quality export"
uid: 01a2bf4e-22a3-7572-9614-1589b60c0173
alias: e003
state: "in_progress"
date: 2026-12-29
lead: "Files that a print shop can use, and that can be painted again."
related: ["f005", "f006", "f007", "f008", "b001", "b002"]
---

## Overview

Export is the main strength of accent-paintr. This epic covers size, color depth and the information in the file.

## Problem

- Print sizes have to be worked out by hand from pixels and scale.
- PNG files have 8 bits per color channel.
- A file does not say which seed and settings made it, apart from the seed in its name.
- Large exports fail with an OpenGL error number, and long ones show no progress.

## Target

One command exports a painting at a paper size, and the file holds everything needed to paint it again.

## Risks

- Large pictures need much graphics memory: 5120 by 6500 pixels took a peak of about 3.7 GB on the test Mac.
