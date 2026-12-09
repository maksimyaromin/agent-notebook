# Working in this repository

agent-notebook puts a team's rules and decisions into a coding agent's session when they apply. It keeps them, with tasks and notes, as records under `.agent-notebook/`, one Markdown file each, checked against the code they describe, and `anb` is its command. The core library in `crates/anb-core` is a Rust library behind a storage trait, and `crates/anb` is the command line around it. Using the tool is the subject of [the documentation](./docs/index.md), and the [README](./README.md) is its short form.

This file is for whoever changes that code, human or agent. `CLAUDE.md` is a link to it.

## Verifying a change

```sh
./scripts/check.sh              # what CI runs: format, clippy, tests, doctests, rustdoc, the renderings, the setup, the notebook
pnpm install && pnpm docs:check # the docs job: the site builds, every page reachable, every link resolves
```

`rust-toolchain.toml` pins the Rust toolchain and `.nvmrc` the Node version; rustup and pnpm pick them up. Three committed trees are renderings of the binary, and `./scripts/check.sh` fails when they drift: `anb skill .agents/skills/anb` and `anb skill .claude/skills/anb` regenerate the skill, and `./scripts/docs-reference.sh` renders the two lookup pages and every output block of a page that names a fixture.

## Conventions

Each convention is a rule in `.agent-notebook/rules/`. A rule without paths applies to every change and arrives when a session starts. A rule with paths arrives when a file it names is first read or changed, so a session working on the documentation never reads the release rule.

| Rule | Explained on |
|---|---|
| [Changes reach main by pull request, in conventional commits](./.agent-notebook/rules/rule.changes-reach-main-by-pull-request.md) | [Change agent-notebook](./docs/contributing/change-agent-notebook.md#commit-and-pull-request) |
| [Committed text is written for a stranger](./.agent-notebook/rules/rule.committed-text-is-written-for-a-stranger.md) | the rule itself |
| [Every text anb prints and every page of the documentation is plain engineering English](./.agent-notebook/rules/rule.plain-engineering-english.md) | [Change agent-notebook](./docs/contributing/change-agent-notebook.md#tests) |
| [Every text anb prints comes from the catalog](./.agent-notebook/rules/rule.every-text-comes-from-the-catalog.md) | [Change agent-notebook](./docs/contributing/change-agent-notebook.md#tests) |
| [A test specifies one behaviour through the interface its callers use](./.agent-notebook/rules/rule.a-test-specifies-one-behaviour.md) | [Change agent-notebook](./docs/contributing/change-agent-notebook.md#tests) |
| [A comment states a fact a stranger can check](./.agent-notebook/rules/rule.a-comment-states-a-fact.md) | the rule itself |
| [A Markdown paragraph or list item is one physical line](./.agent-notebook/rules/rule.a-markdown-paragraph-is-one-line.md) | the rule itself |
| [Rendered files are regenerated from the binary, never edited](./.agent-notebook/rules/rule.rendered-files-are-regenerated.md) | [Change agent-notebook](./docs/contributing/change-agent-notebook.md#text-that-moves-with-code) |
| [A page of the documentation is in the sidebar, and its output blocks are generated](./.agent-notebook/rules/rule.a-page-is-in-the-sidebar.md) | [Change agent-notebook](./docs/contributing/change-agent-notebook.md#text-that-moves-with-code) |
| [A change to what anb does updates the documentation in the same pull request](./.agent-notebook/rules/rule.a-change-updates-the-documentation.md) | [Change agent-notebook](./docs/contributing/change-agent-notebook.md#text-that-moves-with-code) |
| [anb-core reads and writes only through its traits](./.agent-notebook/rules/rule.anb-core-reads-and-writes-only-through-its-traits.md) | [Change agent-notebook](./docs/contributing/change-agent-notebook.md#where-behaviour-belongs) |
| [A release moves every package to one version and tags it with the date](./.agent-notebook/rules/rule.a-release-moves-every-package-to-one-version.md) | [Release a version](./docs/contributing/release-a-version.md) |

## Notebook of this repository

The decisions in `.agent-notebook/decisions/` are bound to the lines that carry them out: when those lines change, `./scripts/check.sh` fails until someone reads the decision and confirms it, edits it or replaces it.

The notebook is set up for Claude Code with `anb setup --agent claude-code --rules native --ci none`. The hooks in `.claude/settings.json` bring the current task and the decisions, and Claude Code loads the rule files itself through the link `.claude/rules/agent-notebook`. Any other agent gets the same texts from `anb context` and `anb context <path>`, as the block at the end of this file says. CI runs the check through `./scripts/check.sh`, with the binary built from the same commit and the whole history fetched, so a failing binding names the commit that changed its lines.

The hooks and the block run `anb` from the path, and it has to be at least the version that `min-version` in `.agent-notebook/config.toml` names. `cargo install --path crates/anb --locked` installs the build of this checkout. `cargo run --quiet -- <command>` runs it without installing, which is how a change to anb is tried on this notebook first.

Records are written with the command, so that names, authors, dates and checksums stay right. A session resumes the current task that the session-start text names, and `anb start <task>` makes another task current in this working tree. Progress goes into the task's log with `anb log`, and a task ends with `anb close --outcome`. A decision about code is written with `anb add decision --path '<file>#L<first>-L<last>'`. A friction met with the tool itself is a finding: a log entry on the task it burdens, or a task of its own. A personal practice goes under `local/` with `anb add --local`, or into the global notebook with `--global`, and never stands in for a shared record.

## Layout

| Path | What it holds |
|---|---|
| `crates/anb-core` | the record and its grammar, bindings and their checksum, the notebook, check, the context a session receives, the writing commands, settings, and the migration from format 1 |
| `crates/anb` | the command line: clap, the catalog of every printed text, the reports, filesystem storage, git, the harness adapters and hooks, setup and its wizard, update, and skill generation |
| `.agents/skills/anb` | the reference skill the tool installs into projects, rendered from the binary |
| `docs/`, `apps/docs` | the documentation and the [Astro Starlight](https://starlight.astro.build/) app that serves it; `tools/docs/check.mjs` is the docs check |
| `packages/` | the npm shim package and one package per platform; `scripts/release/` the release tooling |
| `scripts/measure/` | the programs behind the numbers on the measurements page; nothing there is shipped |
| `.agent-notebook/` | this repository's notebook |
| `.claude/` | what `anb setup` wrote for Claude Code: the hook entries, the reference skill and the link to the rules; anything else in it belongs to one machine and is ignored |

## Reading order

[agent-notebook](./docs/index.md) explains what the tool is for. [Records](./docs/documentation/records.md) and [Bindings](./docs/documentation/bindings.md) are the model the Core enforces, and [Messages](./docs/documentation/messages.md) lists every diagnostic and refusal a command prints. [Change agent-notebook](./docs/contributing/change-agent-notebook.md) is the workspace and the gate. `anb list rules` and `anb list decisions` list the standing knowledge, `anb list --archive` adds ended work with its outcomes, and `anb show <name>` prints one record whole, with the records that name it.

<!-- agent-notebook:begin -->
This repository keeps what the team knows in `.agent-notebook/`, one Markdown file per record: `rules/`, `decisions/`, `notes/` and `tasks/`. `archive/` holds records that have ended.
Before you decide how something should work, look for a record: `anb list <text>` searches names and titles, and the files are plain Markdown.
If no line beginning `agent-notebook:` was printed when this session started, run `anb context` now, and run `anb context <path>` before you change a file.
`anb --help` lists the commands.
<!-- agent-notebook:end -->
