---
title: A comment states a fact a stranger can check
author: Maksim Yaromin
agent: claude-code
created: 2026-12-09
tags: text
paths:
  - crates/**/*.rs
  - scripts/**
  - .github/workflows/**
---
A comment says what the code cannot say for itself: a constraint, an outside fact with its source, or why a line that looks wrong is right. A comment that restates the code, tells the history of a decision or defends it is deleted.

The code says what it does, and a decision bound to its lines says why. A comment that repeats either one drifts away from it.
