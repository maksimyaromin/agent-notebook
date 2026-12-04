---
title: Working memory for coding agents
description: 'Working memory for coding agents: records in plain Markdown, checked against the code and delivered to agent sessions.'
template: splash
hero:
  title: agent-notebook
  tagline: Working memory for projects built with coding agents.
  actions:
    - text: Get started
      link: start/quickstart/
      icon: right-arrow
    - text: Commands
      link: reference/commands/
      variant: minimal
---

A coding session leaves more than code behind: rules the team works by, decisions about how the code should behave and why, and unfinished work to return to. agent-notebook keeps them as Markdown files in `.agent-notebook/`, one record per file, committed and reviewed with the code.

A decision can be bound to the lines of code that carry it out. `anb check` compares the bound lines with the code and fails when they moved, changed or were deleted, in CI like a test, so a record that no longer matches its code fails the build.

`anb context` prints what a session should know: the current task and the rules when the session starts, the records bound to a file before the agent changes it, and the records whose names match a message. `anb setup` installs hooks that print the same texts in Claude Code, Codex and Pi, or a block in `AGENTS.md` for other agents.

```sh
anb setup --yes
anb context
anb check
```

The files are plain Markdown that people and agents read without installing anything. agent-notebook uses the same tool for its own development, and its notebook is public with the source; the [development guide](contributing/development.md) explains where to find it.

[Get started](start/quickstart.md) with the default setup, read [what it is](start/what-it-is.md), or look up [the format of a record](reference/records.md). The [command reference](reference/commands.md) is rendered from the binary.
