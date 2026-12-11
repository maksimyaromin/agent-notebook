---
title: Change agent-notebook
description: Where a change to the code, the skill or the documentation goes in this repository, and what has to pass before it merges.
---

A change to agent-notebook goes into one of the crates, into a text the binary renders, or onto a page of the documentation. It reaches `main` through a pull request, once CI is green. CI runs the same commands you can run in your checkout first: `./scripts/check.sh` for the code and the rendered texts, and `pnpm docs:check` for the documentation.

## Read what was decided first

This repository keeps its own notebook in `.agent-notebook/`, so the reason behind a piece of code is often a record in your checkout:

```sh
cargo run --quiet -- context
cargo run --quiet -- list rules
cargo run --quiet -- list tasks --archive
```

`context` prints the current task and the rules, and `list tasks --archive` adds the closed tasks to the open ones. `cargo run --quiet -- show <name>` prints one record in full: a closed task with the outcome that says how it ended, or any record with its bindings and the records that name it.

Before you reopen a design question, read the record that decided it. If your change moves a constraint, write the new decision with its reason and bind it with `--path` to the code it governs, so that `anb check` reports the next change to that code.

`cargo install --path crates/anb --locked` puts this checkout's `anb` on your path, and then you can drop the `cargo run --quiet --` prefix.

A problem report is most useful as a command and the reply it printed, or as the part of an agent session where the tool got in the way: a reply that left out what the agent needed next, or a skill instruction you handle differently. If you rewrote part of the workflow and used it, say what you changed and how it went. The reference skill's wording is in the catalog, `crates/anb/src/catalog.rs`, and a pull request that changes it is reviewed like one that changes the code.

## Where behaviour belongs

Before you add a restriction, ask whether the records stay valid without it. A loop of `supersedes` between decisions, or a task that is its own ancestor, leaves the notebook unable to say which record holds. `anb check` reports those, and a rule of that kind belongs in the core library. How many tasks a person keeps open is the team's business, so a limit on it goes into the guidance the reference skill gives an agent, and never into a refusal.

`crates/anb-core` is the core library. It holds the record and its grammar, bindings and their checksum, the notebook and its queries, `check`, the text a session receives, the writing commands, the settings, and the migration from format 1. It has no filesystem, no git, no network and no clock. It keeps records through the `Storage` trait, in strings and paths relative to the notebook, and reads the repository's files through `Tree` and their history through `History`. Its caller passes in the date and the author. It ships one storage adapter, `MemoryStorage`, so a test runs the same notebook operations as the command line, with no temporary directory and no shell.

`crates/anb` is the command line around it. It holds the catalog of every text the tool prints, the reports, the filesystem adapter, git, the adapter for each agent and `anb hook`, setup and its wizard, `anb update`, and the rendering of the skill. Every call to git goes through this crate. While git fails in a repository, `anb check` and every command that writes to the project's notebook refuse with `error[git-failed]`, and a reading command that needs git still answers, after `warning[git-failed-reading]`.

This crate also keeps writing commands apart. A writing command such as `add`, `start`, `log`, `close`, `bind`, `archive` or `check --fix` takes one lock in the notebook's `local/state/` before it reads the notebook and holds it to the end, so two writing commands never interleave. Reading commands (`list`, `show`, `context`, plain `check` and the hook) take no lock, and neither does `anb setup`. An archive move writes the new file before it removes the old one, so a reader that runs at that moment can see the record in both places.

`scripts/measure/` holds the programs behind the published numbers. They're workspace members, so `./scripts/check.sh` builds and lints them, and none of them ships. A number they produce goes on [Measurements](../sources/measurements.md), with the conditions it holds under, before any other page prints it.

## What a change must keep

Existing notebook files, and the agents that read the replies, both depend on these:

- Bytes outside the edit. The grammar keeps each field's raw text, so a command rewrites only what it changes. That holds in a malformed file too.
- A repeated command. `anb start` on the task that is already current leaves its file byte for byte as it was. `anb archive` on an archived record refuses with `error[archived]` and a help line that names `anb restore`.
- Recovery. A storage failure in the middle of an operation over several files leaves a state that the next run can find and finish. Nothing assumes a rollback.
- A short reply that says how to go on. `anb list --limit 2` ends with `2 records, 2 more: pass --limit`, so a cut list never reads as the whole one. A refusal prints its code and a help line, and [Messages](../documentation/messages.md) lists each one.
- Session reads on live work. What a session receives comes from the working set. Measure a query on a small working set with a large archive behind it, because a test notebook without an archive hides what deep archived history costs.

## Tests

A test specifies one behaviour that a caller can observe, through the interface that caller uses. Its expected value comes from what the tool promises, never from running the code and copying the result. A refactor that keeps the behaviour keeps the tests. A regression test fails while the defect is there.

Core tests in `crates/anb-core/tests` go through `Storage` on `MemoryStorage`. Property tests cover preservation and the checksum, and the conformance vectors are under `tests/vectors`. Tests in `crates/anb/tests` run the binary against temporary directories, and each command's tests are under `tests/commands`.

Every sentence the tool prints is written in one place, `crates/anb/src/catalog.rs`. `crates/anb/tests/catalog.rs` prints a sample of each one into a single snapshot, `crates/anb/tests/snapshots/catalog__every_text_of_the_catalog.snap`. A change of wording shows up as a diff of that file, and that diff is where the tool's texts get reviewed. The texts are plain engineering English, with one word for each concept across the replies, the skill and the documentation, and no dash joining two clauses.

## Run what CI runs

`rust-toolchain.toml` pins the Rust toolchain and `.nvmrc` the Node version, and rustup and pnpm pick them up. Then:

```sh
./scripts/check.sh
pnpm install --frozen-lockfile
pnpm docs:check
```

`./scripts/check.sh` runs these in order and stops at the first failure:

- `cargo fmt --check`, and clippy over the workspace with warnings as errors.
- The tests, through `cargo nextest` when it is installed and `cargo test` otherwise, then the doctests on their own.
- rustdoc with warnings as errors, private items included, so a broken link in the API docs fails.
- `anb skill --check` for `.agents/skills/anb` and for `.claude/skills/anb`, and for each a comparison with a fresh rendering that also fails on a file the binary no longer renders.
- `anb setup --check`, which fails when a part setup wrote for Claude Code differs from what the binary writes now.
- `anb check` on this repository's own notebook.
- `./scripts/docs-reference.sh --check`, which fails when a rendered page differs from what the binary prints now.
- The tests of the release scripts that check a tag and a Linux binary.

`pnpm docs:check` runs its programs one after another. `tools/docs/check.mjs` reads the sources, builds the site and reads what the build wrote, and fails when:

- the sidebar misses a page under `docs/` or names a page that doesn't exist;
- a relative link doesn't resolve to a file, or names a heading the file doesn't have;
- a table in a page has more than nine columns;
- a built page refers to a file of the site the build didn't write;
- a built page shows an en dash or an em dash outside code.

`tools/docs/browsers.mjs` then opens every page in Chromium, the engine the site is checked in, at widths from 320 to 2505 pixels, a laptop's 1280 among them, and fails when:

- a page scrolls sideways;
- a line of text leaves the content box of the block that holds it, an ancestor that clips sideways cuts it, it runs over a line of another block, or a control or a positioned box drawn above it covers it, other than the copy button Expressive Code puts over the top right corner of a code block;
- no line of text is measured in a part of the page that shows text: the text column, the menu, the outline or the header;
- a link of the header, the menu or the outline ends outside the window;
- a link or button of the header is wider than its box, or an ancestor cuts it, with the site's faces in use or with every font file refused;
- a table, a code block or a list of facts leaves an edge of the text column;
- a code block scrolls sideways;
- an element of code outside a heading is drawn without the script letterforms and the ligatures of the code face (the features `ss02`, `calt` and `liga`);
- tables of one page whose heading rows read the same don't share their column edges;
- at 390, 1440 and 2505 pixels, a long line of code continues inside a word shorter than half a line instead of at a space or after a separator;
- a row of a code block at 390 pixels holds a number of characters other than the longest word `apps/docs/src/code-blocks/wrap.js` keeps whole, the two characters that start a continuation and half a character to spare;
- a continuation of a wrapped line of code starts left of its line's first character where a row starting there holds the line's longest word kept whole with half a character to spare, or less than two characters into the block where it does not;
- a word of code kept whole that a continuation row could hold is split across rows, a longer word starts a new row while the spaces before it and its first part fit the room left on the row before, a row of code ends in the dashes of an option or in a colon before a digit, or a row of code begins with a comma.

Every check in that list is made with the site's faces in use. Each width first loads every face into the browser's cache, and a page on which a face of the site is still loading or has failed is a failure and isn't measured. The header is measured once more on two pages at each width with every font file refused, and there a page on which a face of the site is loaded is a failure too.

The same program also loads six pages (the front page, Setup, Settings, Commands, Measurements and Recipes) at 390 and 1440 pixels, once as served and once with the faces three seconds late, and fails when a heading moves after the first text is drawn. On the load as served, a frame in which a face arrives is excepted, since a browser can lay out text in a fallback unseen while a face loads and set it again when the face comes. With the faces late, a move in any frame fails.

Last, in Chromium at 1440 pixels, it reads Settings and Reviewing a change in both themes and measures the contrast of each pair of colours the site sets text in: on the page, in the outline, in the menu, in the brand's lockup, in the header's controls, on a pager's card, in code blocks and their titles, in the feedback a copy shows, and on the added and removed lines of a diff. A pair fails when it can't be measured or falls under 4.5. The pairs set under 4.5 on purpose in the light theme are the exception: they fail when their ratio changes from the one the check writes down for them. In both themes it also reads every terminal block of every page, and fails when a command row has no character in a syntax colour, when an output row has one, or when no page has a terminal block.

`tools/docs/navigation.mjs` runs last. It moves between pages in Chromium, at 1440 pixels, at 1212 pixels (where the menu stands in its margin and the outline opens from its bar) and on a 390-pixel touch screen. It moves by a link of the menu, of the outline and of the text, by Enter, by Back and Forward, and onto a page that doesn't exist, and it has cases in the light theme, with reduced motion, and over a slow network. A recorder in each page reads the state of every frame before it's painted, and each case waits for a page to settle before it acts again: loaded, its faces in, no transition running, and two frames past. The check fails when:

- a new page's first frames, until it settles, show the menu, the outline, the phone bar, the theme, the header's shadow, the scroll, or the colour, background or rule of the menu's current link, the outline's marked entry or the phone bar's text in another state than the one the page settles in, or show it before its header, menu, outline and title are parsed;
- a transition or an animation runs in a new page's first frame;
- a click on the current link of the menu, or Enter on it, loads a page or leaves the page anywhere but at its top;
- a click in the outline draws the scrolled page with another entry marked than the one it settles on;
- a page reached at a section of it, by Back or by Forward, is drawn first at another scroll than its own;
- a click in a scrolled menu leaves the new page's menu with other groups open or at another scroll;
- a chevron of the menu is drawn part of the way turned;
- the phone menu opens with its current link out of view;
- a page prints an error or a warning, or throws.

A rule also fails when what it reads is missing, so it can't pass on a page whose menu or outline it no longer finds: a click after which no page loads, a page that settles without its menu, its outline, its current link or its marked entry, a menu with no chevron, a phone menu that opens on a deep page without scrolling to its current link.

Each case runs twice, so a pass that depends on timing shows.

The browser is the Chromium that the Playwright version in `package.json` was built for, and `pnpm exec playwright install chromium` fetches it once. `DOCS_BROWSERS=chromium,firefox,webkit` runs the same checks in Firefox and WebKit as well, which the site doesn't promise to pass. `pnpm docs:dev` serves the site while you write.

CI in `.github/workflows/ci.yml` runs on every pull request and every push to `main`. Its `check` job runs `./scripts/check.sh` on Ubuntu with the whole history fetched, so a failing binding names the commit that changed its lines, as an annotation on the pull request. Setup makes links and writes paths, and Windows handles both differently, so the `setup-on-windows` job runs the setup tests there, then installs the published package with npm and with pnpm and prints where each put the binary. The `docs` job runs `pnpm docs:check`.

## Runs that need a real agent

Two scripts start real agent sessions. They need the agent installed and signed in, they spend model calls, and they stay out of CI.

`scripts/harness-facts.sh claude-code`, `codex` or `pi` runs one fixed session in a throwaway repository: it reads a file, changes files, compacts and clears. It records every event the agent sends to its hooks and copies the events into `crates/anb/tests/fixtures/harness/<agent>/`, where the adapter tests replay them. Run it when an agent's release changes what its hooks receive, and commit the new recordings with the adapter change they lead to. It also needs `jq` and `perl`.

`scripts/skill-trigger-test.sh` checks whether Claude Code loads the reference skill on its own. It runs one session with a task the skill is for and one with a task it isn't for. Run it after a change to the skill's description.

## Text that moves with code

Some committed text is a rendering of the binary, and `./scripts/check.sh` fails when it drifts:

```sh
cargo run --quiet -- skill .agents/skills/anb
cargo run --quiet -- skill .claude/skills/anb
./scripts/docs-reference.sh
```

The first two commands write the reference skill in `.agents/skills/anb/` and in `.claude/skills/anb/`, where Claude Code finds it. Its `SKILL.md` is a text of the catalog, and `crates/anb/src/skill/commands.rs` and `skill/messages.rs` render its references, so change the skill in those files and never in the rendered directories. `anb skill` never removes a file, so when the binary stops rendering a reference, delete it yourself. `./scripts/docs-reference.sh` renders the lookup pages, [Commands](../documentation/commands.md) and [Messages](../documentation/messages.md), from those references, along with every output block of a page that names a fixture.

A fixture is a small repository under `scripts/docs-fixtures/` that a page's output blocks are rendered from. `webhook-delivery` is the webhook delivery service that the examples in the documentation run on. A page shows the binary's output through HTML comments, which the site doesn't draw:

- `<!-- fixture: <name> -->` runs the rest of the page in a fresh git repository made from `scripts/docs-fixtures/<name>/`. A second one further down starts again from a fresh copy.
- `<!-- run: <command> -->` runs a command there and shows nothing, for a step the page tells in words.
- `<!-- output -->` makes the next fenced block a transcript. Each line that begins with `$ ` runs in page order, and the script writes under it what it printed to standard output and standard error.

You write the commands and the script writes the output. Every command runs in its own shell at the root of the repository, so a `cd` or an `export` ends with its line. The repository has one commit by Alice Baker. Git dates and record dates are fixed at 2026-12-01, and the home directory is empty, so no personal notebook shows up on a page.

Two optional files can sit next to a fixture's directory. `<name>.message` holds the message of its commit. `<name>.steps/` holds files that a step needs and that aren't part of the repository, such as a patch, and a `run` comment finds a copy of them under `$STEPS`. The script finds a fixture page by any line that begins with the fixture comment, including lines inside a code block, so a page that only shows these comments writes them inline.

A change to what `anb` does updates the documentation in the same pull request, as the rule `.agent-notebook/rules/rule.a-change-updates-the-documentation.md` asks. Edit the page nearest that behaviour, and when a command or a reply moved, regenerate the skill and the rendered pages too.

[Settings](../documentation/settings.md) is written by hand, so a new or renamed setting is edited there. A page links to another by its relative path, such as `../documentation/settings.md`, and the site turns that into its route. A new page gets an entry in `apps/docs/src/sidebar.js`. A page that moves gets a line in `apps/docs/public/_redirects`, so that Cloudflare Pages sends its old address to the new one. The [Markdown export](../sources/documentation-as-markdown.md) links a few pages by URL, in a list in `apps/docs/astro.config.mjs`: Commands, Records, Messages and Settings. If one of them moves, update its URL there by hand, because the docs check doesn't test that list.

`AGENTS.md` at the root of the repository lists the conventions for every committed text, each one a rule in `.agent-notebook/rules/`. A page states a constraint and never the story of how it was decided.

## Commit and pull request

A commit message is a [conventional commit](https://www.conventionalcommits.org/en/v1.0.0/). A commit or a pull request names only its author: no `Co-Authored-By` line, no agent attribution, no generated-with footer. Notebook changes go in with the code they belong to, and `anb check` stays green, since `./scripts/check.sh` runs it. [Release a version](./release-a-version.md) describes how a merged change becomes a version.
