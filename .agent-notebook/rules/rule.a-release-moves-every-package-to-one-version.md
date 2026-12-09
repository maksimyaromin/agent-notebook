---
title: A release moves every package to one version and tags it with the date
author: Maksim Yaromin
agent: claude-code
created: 2026-12-09
supersedes: decision.pre-stable-versioning
tags: release
paths:
  - Cargo.toml
  - packages/*/package.json
  - CHANGELOG.md
  - scripts/release/**
  - .github/workflows/release.yml
---
The Cargo workspace and every npm package carry the same version. A release tag is `vYYYY.MM.DD.MAJOR.MINOR.PATCH`, and its last three parts equal that version; the GitHub release is titled anb followed by the tag, and its assets keep the tag. A compatible fix moves the patch and new behaviour moves the minor. Before 1.0 a minor release may change an interface, with upgrade instructions in the changelog for every command, reply and setting it removes or changes. The major moves only with the maintainer's approval.

`scripts/release/check-tag.sh` refuses a tag that does not match the version, and both publishing jobs run it before anything is published. A published tag, release or changelog entry keeps its name.
