---
title: Book as Markdown
description: 'The three plain-text exports of this book, what each holds, and where an agent in a project and a contributor to agent-notebook start reading.'
---

The site serves this book as plain text, in three files that follow the [llms.txt](https://llmstxt.org/) proposal, so that an agent or a script can read it without a browser:

| File | What it holds |
|---|---|
| [`/llms.txt`](https://agent-notebook.supolka.dev/llms.txt) | the index: what agent-notebook is in two paragraphs, links to the two exports below and to the Commands, Records, Messages and Settings pages |
| [`/llms-small.txt`](https://agent-notebook.supolka.dev/llms-small.txt) | the abridged export: every page in one file, shortened |
| [`/llms-full.txt`](https://agent-notebook.supolka.dev/llms-full.txt) | the complete export: every page in one file, whole |

The site's build writes all three from the same pages you are reading. The abridged export leaves out what a page folds away or sets aside as a note or a tip, and collapses the line breaks and spaces of its prose, so the text between two code blocks becomes one line. Code blocks stay whole in both exports, so every command and every output block reads the same as on the site.

## Which file answers which question

A question about one subject, such as what a refusal means or which setting turns a hook off, is answered by one page, and the index gives its address. A task that needs the whole book in one context, such as a summary of everything the book says about bindings, reads one of the two exports; the abridged one holds the same pages in fewer characters. Every page is also a Markdown file under `docs/` in the repository, with links written as relative paths, so a clone holds the book at the version of the code beside it.

## Where an agent in a project starts

An agent working in a repository that `anb setup` set up does not need the book to use the notebook. The instruction block in `CLAUDE.md` or `AGENTS.md` tells it where the records are and to run `anb context` when no line beginning with `agent-notebook:` reached the session. Where setup installed the [reference skill](../documentation/reference-skill.md), it carries the commands and the messages of the anb that wrote it, the same texts as the [Commands](../documentation/commands.md) and [Messages](../documentation/messages.md) pages, and `anb <command> --help` prints the options of each command. The records themselves are Markdown, readable by any agent that reads files, with anb installed or not. [What a session receives](../documentation/what-a-session-receives.md) says what reaches the agent and when.

## Where a contributor starts

A person or an agent who changes agent-notebook itself starts at `AGENTS.md` at the root of the repository, then [Change agent-notebook](../contributing/change-agent-notebook.md). The book's source is under `docs/`. `scripts/docs-reference.sh` renders the Commands and Messages pages and every output block marked as a fixture from the binary, and every other line of the book is written by hand.
