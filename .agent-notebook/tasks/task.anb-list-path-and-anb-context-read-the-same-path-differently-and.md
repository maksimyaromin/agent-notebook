---
title: anb list --path and anb context read the same path differently, and neither takes the root
author: Maksim Yaromin
agent: claude-code
created: 2026-12-13
task: task.six-frictions-a-repository-met-in-its-first-sessions-on-0-30-0
---
`anb context <path>` reads a path from the directory the command runs in, so `anb context ./src` names `src` and, from `src`, `anb context retry.ts` names `src/retry.ts`. `anb list --path` takes its path as written from the repository root: `anb list --path ./src` selects nothing, and from a subdirectory a relative path selects nothing. In both commands a directory stands for the files under it, but the root cannot be asked for: `anb context .` refuses with `outside`, and `anb list --path .` selects nothing.

The first-touch text names `anb list --path <path>` with a path from the root, so an agent that runs it from a subdirectory gets `0 records` and no hint why.

To decide: whether `list --path` reads a path the way `context` does, and whether the root is a directory like any other. Done when both commands read the same path the same way, with a test run from a subdirectory.
