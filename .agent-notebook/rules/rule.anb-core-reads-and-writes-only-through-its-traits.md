---
title: anb-core reads and writes only through its traits
author: Maksim Yaromin
agent: claude-code
created: 2026-12-09
tags: core
paths:
  - crates/anb-core/src/**
---
The Core has no filesystem, git, network, clock or identity of its own. It keeps records through the `Storage` trait, reads the repository's files through `Tree` and its history through `History`, and receives the date and the author from its caller. Processes, files, locks, git and the harnesses belong to `crates/anb`.

The Core's tests run every notebook operation against storage in memory, without a temporary repository or a shell, and another host can embed the Core with storage of its own.
