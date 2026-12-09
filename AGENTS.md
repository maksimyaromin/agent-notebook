# Working in this repository

agent-notebook keeps a project's working memory as typed records in plain files: tasks, rules, decisions and notes under `.agent-notebook/`, one Markdown file each. Anyone can read the files; agents make changes through the CLI named `anb`. The notebook connects current work to shared knowledge and external sources without replacing a team's ticket system or documentation. The Core is a Rust library behind a storage trait; the command line handles host integration and encoding.

This file is for whoever changes that code, human or agent, and follows the [AGENTS.md](https://agents.md/) format so that any tool looking for one finds it. `CLAUDE.md` links it. Using the tool is the subject of [the book](./docs/index.md); the [README](./README.md) is its short form.

## Verifying a change

```sh
./scripts/check.sh              # what CI runs: format, clippy, tests, doctests, rustdoc, the renderings
pnpm install && pnpm docs:check # the docs job: the site builds, every page reachable, every link resolves
```

`rust-toolchain.toml` pins the Rust toolchain and `.nvmrc` the Node version; rustup and pnpm pick them up. Two committed trees are renderings of the binary and the gate fails when they drift: `anb skill .agents/skills/anb` regenerates the skill, and `./scripts/docs-reference.sh` renders the two lookup pages and every output block of a page that names a fixture.

## The notebook

This repository keeps its working memory in `.agent-notebook/`: tasks, rules, decisions and notes, one Markdown file each. The tool writes the records, so that names, authors, dates and checksums stay right; run it from this checkout:

```sh
cargo run --quiet -- context        # what a session starts with: the current task, the rules, the count of errors
cargo run --quiet -- list <text>    # the records whose name or title matches; `list tasks` lists one type
cargo run --quiet -- show <name>    # one record whole, with its bindings and the records that name it
cargo run --quiet -- --help         # every command
```

`cargo install --path crates/anb` puts `anb` on the path so the prefix can go. The hooks `anb setup` installs run `anb hook` from the path, and `.agent-notebook/config.toml` names the oldest version that may write the notebook. Follow the shipped skill, [`.agents/skills/anb/SKILL.md`](./.agents/skills/anb/SKILL.md). Resume the task the user names, or the current task that `context` prints; `start <task>` makes a task the current task of this working tree and changes nothing for another.

Record the useful difference: a finding, a decision, a remaining uncertainty or a next step that another session would otherwise lose. Routine progress goes into the task's log with `log`; a decision or a note is written with `add` when it deserves a life of its own, and a decision about code is bound to it with `--path`, so that `check` reports when the code changes. Close a task with `close --outcome` and a short account of how it ended, and archive records when they leave the current scope. Leave `anb check` green, and commit notebook changes only when the user authorizes commits.

Shared project meaning belongs in the project notebook. A personal practice belongs under `local/`, which stays on this machine, or in the global notebook in the home directory; `add --local`, `add --global` and `move` put a record there, and neither place supplies a missing shared record. A friction met with the tool itself is a finding: a log entry on the task it burdens, or a task of its own when follow-up work is needed.

## Layout

| Path | What it holds |
|---|---|
| `crates/anb-core` | the record and its grammar, bindings and their checksum, the notebook, check, the context a session receives, the writing commands, settings, and the migration from format 1; no filesystem, git or network of its own |
| `crates/anb` | the command line: clap, the catalog of every printed text, the reports, filesystem storage, git, the harness adapters and hooks, setup and its wizard, update, and skill generation |
| `.agents/skills/` | the skill the tool installs into projects, `anb`, rendered from the binary |
| `docs/`, `apps/docs` | the book and the Astro Starlight app that serves it; `tools/docs/check.mjs` is the docs check |
| `packages/` | the npm shim package and one package per platform; `scripts/release/` the release tooling |
| `.agent-notebook/` | this project's own notebook |

## Conventions

| Rule | Where it is owned |
|---|---|
| A test specifies one observable behaviour through the interface callers use; expected values come from the promise, never from running the code. | [Change agent-notebook](./docs/contributing/change-agent-notebook.md) |
| A comment states a fact a stranger can check; a comment that restates the code, records a decision's history or defends it is deleted. | this file |
| Every text the tool prints, every skill it renders and every page of the book is plain engineering English: one word per concept across every surface, sentence-case headings, no dash as a connective in prose. The reply shapes are a contract of their own. | [Change agent-notebook](./docs/contributing/change-agent-notebook.md), [Messages](./docs/documentation/messages.md) |
| Committed text is self-contained: it never points at a file outside this repository, and it states a constraint rather than citing where it was decided. | this file |
| Code, comments, commit messages and docs are in English. In prose the project is agent-notebook; `anb` is the command, the crate names, the `ANB_` variables and the record ids. | this file |
| A commit message is a [conventional commit](https://www.conventionalcommits.org/en/v1.0.0/). A commit names its author and nobody else: no agent attribution, no `Co-Authored-By`, no `Generated with`, in any commit message or pull request text. | this file |
| main moves only by pull request with a green CI check, never by direct push. | this file |
| A markdown paragraph or list item is one physical line, however long; editors soft-wrap, hard wraps corrupt diffs. | this file |
| A new page under `docs/` joins `apps/docs/src/sidebar.js`; the docs check fails a page the sidebar misses and an entry that names no page. | [Change agent-notebook](./docs/contributing/change-agent-notebook.md) |
| A behaviour change edits the page nearest that behaviour in the same pull request, and regenerates the skill and the lookup pages when a command or a reply moved. | this file |

## Reading order

[Beside CLAUDE.md, AGENTS.md and auto memory](./docs/start/beside-claude-md-agents-md-and-auto-memory.md) explains the product's boundaries. [Records](./docs/documentation/records.md) is the model the Core enforces, and [Messages](./docs/documentation/messages.md) every diagnostic and refusal a command prints. [Change agent-notebook](./docs/contributing/change-agent-notebook.md) is the workspace and the gate. The notebook itself records the project's reasoning: `cargo run --quiet -- list` lists the current records, `list rules` the standing rules, and `list --archive` includes ended work. Use `show <name>` to read a record whole, with its outcome.

<!-- agent-notebook:begin -->
This repository keeps what the team knows in `.agent-notebook/`, one Markdown file per record: `rules/`, `decisions/`, `notes/` and `tasks/`. `archive/` holds records that have ended.
Before you decide how something should work, look for a record: `anb list <text>` searches names and titles, and the files are plain Markdown.
If no line beginning `agent-notebook:` was printed when this session started, run `anb context` now, and run `anb context <path>` before you change a file.
`anb --help` lists the commands.
<!-- agent-notebook:end -->
