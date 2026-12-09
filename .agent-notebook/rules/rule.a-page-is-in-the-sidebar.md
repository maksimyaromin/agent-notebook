---
title: A page of the documentation is in the sidebar, and its output blocks are generated
author: Maksim Yaromin
agent: claude-code
created: 2026-12-09
tags: docs
paths:
  - docs/**
  - apps/docs/src/sidebar.js
---
A new page under `docs/` joins `apps/docs/src/sidebar.js`; the docs check fails a page the sidebar misses and an entry that names no page. A block under `<!-- output -->` is written by `./scripts/docs-reference.sh`, which runs the binary on the page's fixture from `scripts/docs-fixtures/`.

A reader reaches a page through the sidebar, and an output block typed by hand stops matching the binary at its next change.
