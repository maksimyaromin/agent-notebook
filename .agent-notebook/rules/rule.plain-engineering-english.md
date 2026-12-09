---
title: Every text anb prints and every page of the documentation is plain engineering English
author: Maksim Yaromin
agent: claude-code
created: 2026-12-09
supersedes: decision.the-cli-speaks-one-plain-word-per
tags: text
paths:
  - crates/anb/src/catalog.rs
  - crates/anb/src/skill/**
  - docs/**
  - README.md
---
One word per concept across the command line, the replies, the skill and the documentation; sentence-case headings; no dash as a connective in prose. In prose the project is agent-notebook, and `anb` is the command, the crate names, the `ANB_` variables and nothing else. The shapes of the replies are a contract of their own, listed in `docs/documentation/messages.md`.

A new word is judged by four criteria: the plainest word an engineer already uses for the concept, never one borrowed from another field; one word per concept and the fewest words overall; an apt everyday word over a made-up synonym; a word that is easy to say and to type. A new word enters only for a concept no existing word covers.

An agent repeats these words back to people. Two words for one thing make every reader guess whether the things differ.
