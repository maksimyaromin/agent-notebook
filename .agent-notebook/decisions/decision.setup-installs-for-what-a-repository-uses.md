---
title: setup installs for the agents and the CI a repository already uses
author: Maksim Yaromin
agent: claude-code
created: 2026-12-09
supersedes: decision.setup-wires-only-the-agents-named
tags: setup
paths:
  - path: crates/anb/src/setup.rs#L133-L179
    checksum: 1a95143c67a2490f
  - path: crates/anb/src/setup.rs#L162-L173
    checksum: 161021f598d54130
---
`anb setup` takes `.claude/` or `CLAUDE.md` as Claude Code, `.codex/` as Codex, `.pi/` as Pi, and `AGENTS.md` alone as an agent that reads it. The first setup of a notebook also takes `.github/workflows/` as GitHub Actions and `.gitlab-ci.yml` as GitLab CI; a later setup installs the CI job only where it is installed already. `--agent` and `--ci` replace what was found for their own part.

A file for a tool the team does not run reads as a commitment in `git status`, and a file the team deleted must not come back at the next run. An agent's directory shows that the team uses the agent; a CI directory shows only that the repository has CI, not that the team wants anb's job in it. Installing for every agent was rejected for that reason, and refusing without `--agent` gave way to the marks, because the repository already says which agents it uses.
