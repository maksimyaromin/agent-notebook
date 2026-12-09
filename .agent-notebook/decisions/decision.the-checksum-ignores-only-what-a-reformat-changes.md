---
title: The checksum ignores line endings, trailing whitespace and shared indentation, and nothing else
author: Maksim Yaromin
agent: claude-code
created: 2026-12-09
tags: check
paths:
  - path: crates/anb-core/src/binding/checksum.rs#L253-L264
    checksum: 091c6e0c44e25a8e
---
Lines that move, shift, are indented or dedented together, or change their line endings keep their checksum. Any other change is `modified`, whitespace inside a line included, and so is a change to the indentation of one line, which changes the meaning of Python, YAML and a Makefile. `docs/documentation/bindings.md` defines the checksum step by step.

A second form that ignores all whitespace was not added. Replayed over the history of this repository's `crates/` and of a TypeScript monorepo, the checksum reported a whitespace-only change in 0 of 750 `modified` reports and in 2 of 1,530. One needless confirmation in hundreds costs less than a looser checksum that lets a re-indented line pass as unchanged.
