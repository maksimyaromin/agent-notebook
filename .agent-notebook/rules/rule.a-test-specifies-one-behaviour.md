---
title: A test specifies one behaviour through the interface its callers use
author: Maksim Yaromin
agent: claude-code
created: 2026-12-09
tags: tests
paths:
  - crates/*/tests/**
---
A test names one observable behaviour and drives it the way a caller does: the Core through `Storage`, the command line through the binary. The expected value comes from the promise the behaviour makes, never from running the code and copying what it printed.

A test copied from the output passes on the defect it was meant to catch, and a test of internals breaks on every refactor that keeps the behaviour.
