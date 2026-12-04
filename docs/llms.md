---
title: llms.txt and AGENTS.md
description: 'Plain Markdown exports of the book, and where an agent that uses or develops anb starts.'
---

## Read the book as Markdown

The published site provides exports following the [llms.txt](https://llmstxt.org/) proposal:

| File | Contents |
|---|---|
| `/llms.txt` | An introduction and links to the documentation |
| `/llms-small.txt` | An abridged copy of each page |
| `/llms-full.txt` | The complete book |

Use the index to choose a page, or the full export when the task needs the whole book.

## Use a notebook in a project

`anb setup` installs the reference skill where each agent finds skills, a short block in the agent's instructions, and hooks that print what a session should know. In a session without hooks, `anb context` prints the current task and the rules, and `anb context <path>` prints the records bound to a file before it changes. `anb --help` and `anb <command> --help` list the commands, and `--json` prints the typed fields of any reply.

Reading needs no installation and no skill. Records are Markdown files under `.agent-notebook/` with a short frontmatter, meaningful titles and links to related records or outside sources, so an agent that only reads the repository's files can still use them. [Records and files](reference/records.md) describes the format.

## Change this repository

Read `AGENTS.md` at the repository root; `CLAUDE.md` links to it. The project's working history is in `.agent-notebook/`, and [Development](contributing/development.md) describes the workspace and checks.
