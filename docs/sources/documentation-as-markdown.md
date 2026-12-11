---
title: Documentation as Markdown
description: 'The plain-text exports of this documentation, what each holds, and where an agent in a project and a contributor to agent-notebook start reading.'
---

An agent or a script can read this documentation without a browser. The site serves it as plain text, in files that follow the [llms.txt](https://llmstxt.org/) proposal:

| File | What it holds |
|---|---|
| [`/llms.txt`](https://agent-notebook.supolka.dev/llms.txt) | the index: a short description of agent-notebook, with links to both exports below and to the Commands, Records, Messages and Settings pages |
| [`/llms-small.txt`](https://agent-notebook.supolka.dev/llms-small.txt) | the abridged export: every page in one file, shortened |
| [`/llms-full.txt`](https://agent-notebook.supolka.dev/llms-full.txt) | the complete export: every page in one file, whole |

The site's build writes all of them from the same pages you're reading. The abridged export leaves out what a page folds away or sets aside as a note or a tip, and collapses the line breaks and spaces of its prose, so the text between two code blocks becomes one line. Code blocks stay whole in both exports, so every command and every output block reads the same as on the site.

## Which file answers which question

For a question about one subject, such as what a refusal means or which setting turns a hook off, one page has the answer, and the index gives its address. For a task that needs the whole documentation in one context, such as a summary of everything it says about bindings, read one of the exports. The abridged one has the same pages in fewer characters.

Every page is also a Markdown file under `docs/` in the repository, with links written as relative paths, so a clone has the documentation at the version of the code next to it.

## Where an agent in a project starts

An agent working in a repository that `anb setup` set up doesn't need the documentation to use the notebook. The instruction block in `CLAUDE.md` or `AGENTS.md` tells it where the records are, and to run `anb context` when no line beginning with `agent-notebook:` reached the session.

Where setup installed the [reference skill](../documentation/reference-skill.md), the skill has the commands and the messages of the `anb` that wrote it, the same texts as the [Commands](../documentation/commands.md) and [Messages](../documentation/messages.md) pages, and `anb <command> --help` prints the options of each command. The records themselves are Markdown, so any agent that reads files can read them, with or without `anb` installed. [What a session receives](../documentation/what-a-session-receives.md#when-text-arrives) says what the agent gets and when.

## Where a contributor starts

A person or an agent who changes agent-notebook itself starts at `AGENTS.md` at the root of the repository, then reads [Change agent-notebook](../contributing/change-agent-notebook.md). The source of the documentation is under `docs/`. `scripts/docs-reference.sh` renders the Commands and Messages pages and every output block from the binary, and every other line is written by hand.
