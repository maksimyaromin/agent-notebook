---
title: Every text anb prints comes from the catalog
author: Maksim Yaromin
agent: claude-code
created: 2026-12-09
tags: text
paths:
  - crates/anb/src/**
---
A headline, a help line, a refusal or a line of setup is written in `crates/anb/src/catalog.rs`, never inline where the code prints it. The code passes typed values, and the catalog turns them into words.

With every text in one file, a word changes in one place, the snapshot test in `crates/anb/tests/catalog.rs` shows every text in one review, and the skill and the reference pages are rendered from the same source.
