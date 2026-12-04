---
title: Every behaviour has a test run by node --test
author: Alice Baker
agent: claude-code
created: 2026-12-01
links:
  - .specify/memory/constitution.md
---
Every behaviour MUST have a test that `node --test` runs. A change that adds or alters a behaviour MUST add or update its test in the same change, and `node --test` MUST pass before it is merged.

Rationale: a behaviour without a test can break unnoticed.
