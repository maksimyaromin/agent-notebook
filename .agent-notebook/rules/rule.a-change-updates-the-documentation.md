---
title: A change to what anb does updates the documentation in the same pull request
author: Maksim Yaromin
agent: claude-code
created: 2026-12-09
tags: docs
paths:
  - crates/*/src/**
---
A change that moves a command, a reply, a setting or a file anb writes edits the page of the documentation nearest that behaviour, and regenerates the skill and the lookup pages, in the same pull request.

The documentation is the contract a user reads. A pull request that changes the behaviour alone leaves the documentation promising the old one until somebody trips over it.
