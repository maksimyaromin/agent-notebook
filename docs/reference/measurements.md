---
title: Measurements
description: 'What was measured before a number or a rule was fixed: the method, the data and the results.'
---

This page records measurements the design depends on. Each section gives the question, the method, the numbers and what the numbers do not show. The programs live under `scripts/measure/` and run on any git repository.

## How strict the checksum is

The checksum of a bound range ignores line endings, trailing whitespace and indentation that the whole range shares. It reports every other difference as `modified`, including a difference that is whitespace only, such as columns re-aligned or a line wrapped differently. The question is how often that happens, because each such report costs a person or an agent one confirmation that was not needed.

### Method

`scripts/measure/checksum-strictness` takes a repository, a directory in it and a start commit. It does the following.

1. It reads the text files of the directory at the start commit. It leaves out a file with a NUL byte, a file over 512 KiB, a file with a line over 500 bytes, lock files (`*.lock`, `*.lockb`, `package-lock.json`, `npm-shrinkwrap.json`, `pnpm-lock.yaml`) and leftover copies (`.bak`, `.orig`): those are binaries, generated, minified or duplicates.
2. It cuts each file into blocks without any knowledge of the language. A block opens on a line that is followed by a line indented further. It reaches the last line of the run of lines indented further than the opener, and one line more when the next line sits at the opener's indentation and holds only closing punctuation (`}`, `)`, `]`, `;`, `,`, `>`).
3. A function-sized range is a block at most one level deep (a function in an impl, a method in a class) whose length is between the first and the third quartile of the lengths of such blocks of three lines or more in the same directory at the start commit. The definition comes from the data: it is the length that half of the blocks a person would bind in that code have. The band is printed with every result, and `--band` replaces it.
4. It follows each range through the first-parent commits that touch the directory, from the start commit to a chosen end. For each commit it reads `git diff -M -U0`, moves the range to where its lines are now, and checks it as a binding is checked: the checksum at the new place, then a search of the whole file for a window of the same length with the recorded checksum. A range found by that search counts as unchanged.
5. A range that is not found is reported `modified`. The report is whitespace only when the old and the new text have the same characters apart from whitespace. A range reported `modified` is then confirmed: the next commit checks the new text.
6. Each whitespace-only report is classified, in this order: lines joined or split; spacing inside a line; a tab turned into spaces or the reverse; indentation of some lines; blank lines added or removed.

The program also counts the ranges that contain a pair of neighbouring non-blank lines whose indentations are not related, that is, neither is the other with characters added. Such a pair exists only where tabs and spaces mix. For it, a shared shift of indentation changes the checksum, and a change to one line's indentation may not.

Both texts of a range come from the diff, so the measurement reads no history that git does not give: a range follows its edit, a file follows its rename, and a deleted file ends its ranges. Checks are counted only for files a commit changed, because the others are unchanged by definition.

### Data

| | This repository | A private TypeScript monorepo |
|---|---|---|
| Directory | `crates/` | `libs/` |
| Start commit | `050eb21`, the 36th first-parent commit touching the directory | the 290th first-parent commit touching the directory |
| Commits replayed | 33, up to `cbd2602` | 295, up to the tip |
| Function-sized band | 4 to 16 lines | 4 to 14 lines |
| Ranges at the start | 1,179 | 2,492 |
| Files by kind | Rust | TypeScript, TSX, JSON, SQL, CommonJS, Prisma, Protocol Buffers, YAML |

### Results

| | This repository | A private TypeScript monorepo |
|---|---|---|
| Reports of `modified` | 750 | 1,530 |
| Ranges reported at least once | 398 (33.8%) | 876 (35.2%) |
| Reports that are whitespace only | 0 (0.0%) | 2 (0.1%) |
| Of those, spacing inside a line | 0 | 2 |
| Of those, any other kind | 0 | 0 |
| Ranges with a pair of unrelated indentations at the start | 0 of 1,179 | 0 of 2,492 |
| Ranges with such a pair over the history | 0 of 1,929 states | 0 of 4,022 states |
| Reports that involve such a pair | 0 | 0 |

A state is a range as it stands at the start or after a report. The two whitespace-only reports are spacing changes in aligned columns of a Prisma schema.

With the band widened to every block of three to 200 lines, the repository has 1,890 ranges and 1,496 reports, none whitespace only. The monorepo has 4,167 ranges and 3,424 reports, of which 12 (0.4%) are whitespace only, all of them spacing inside a line.

Neither code base indents with tabs. At the start commit this repository has one line that begins with a tab, in a Markdown file; the monorepo has none. Across the replayed history neither added a line that begins with a tab. So the cases where a shared shift changes the checksum could not occur in this data.

### Result

No second form of the checksum is needed on this evidence: the strict checksum reported a change that is whitespace only in 0 of 750 reports in one repository and 2 of 1,530 in the other, and no range in either repository holds a pair of lines whose indentations are unrelated.

### What the numbers do not show

- Commits are the first-parent commits of the directory. In the replayed window of this repository 1 of the 33 commits is a merge; in the window of the monorepo none of the 295 is.
- Both repositories land changes by squash or rebase, so each replayed step is a whole change. A whitespace-only commit made inside a branch cannot be seen, and a repository that keeps its branch commits would show more steps and possibly more whitespace-only reports.
- The replay confirms a range after every report. A team that confirms later sees fewer reports, each covering more edits.
- Two code bases are two samples. A code base indented with tabs, or one that is re-formatted by a tool in a single commit, would give other numbers. The program takes any repository, and the numbers here come from re-running it.
- Reports of `modified` are about a third of the ranges over the replayed period, because the period is long. The number says how much code moved, not how often a person is asked to confirm.

### Reproducing

```sh
cargo run --release -p checksum-strictness -- <repository> <directory> <start-commit> [--end <rev>] [--band MIN-MAX] [--cases N] [--mask]
```

`--cases N` prints N whitespace-only reports and N others, with whitespace made visible; `--mask` replaces every other character with `x` so that a private repository can be inspected by shape alone. `--lengths` prints the quartiles that define the band.

## How long the check and the context take

The check, the three forms of `anb context` and the three questions the check puts to git run on every session start, every first touch of a file and every prompt, so each has to be fast on a notebook many times the largest one in use.

### Method

`scripts/measure/latency` times the release binary and the git queries. A command is timed from the start of its process to its end, with its output thrown away and an empty home directory, so that the machine's own settings and notebooks do not enter the timing. The three forms of `anb context` are the session start, the first touch of a file that a record binds, and a prompt that names a record. `anb hook --agent claude-code` is timed on the same three moments, each given the event Claude Code sends, as recorded for the tests of its adapter, in a copy of the repository into which the hook writes its session state; each run is a new session, so each delivers what the first event of a session delivers. The three git queries are the last commit of a path, the commits since a commit and the removal of a path that git once had, each asked through the library the check uses. The check asks the first two about all the paths that need them in one question, and on the synthetic notebook they are timed as the failing check asks them, for its 420 bound files; the rows of the two real notebooks were timed before that change, for one path. The failing check runs in a copy of the repository in which every bound range of lines is broken, half by inserting a line above it and half by changing its first line, and in which one record cannot be read.

Each operation runs 50 times in a row. Fifty runs give halves of 25, enough to read a median from each, and a 95th percentile that is the third slowest run and not the slowest. The program prints the median of each half beside the whole: where the halves differ much, the machine was changing during the runs and the table says so. The three git queries are timed in the process of the program, through the library the check uses, so their times leave out the start of an `anb` process.

Date 2026-12-04. Machine: an Apple silicon laptop, macOS 26.6.2, git 2.50.1, Rust 1.98.0, release profile. Times are milliseconds.

### Data

| | Records | Where |
|---|---|---|
| A private TypeScript monorepo | 433, after migration | 3,513 files git lists outside the notebook, 388,355 lines of text |
| This repository | 240, after migration | a scratch copy |
| A synthetic notebook | 4,330, ten times the largest real one | generated by the program in the proportions of the monorepo's notebook, with 433 code files of 120 lines, 32 commits, 420 bound ranges |

The monorepo's notebook binds no range of lines in its working set, so its failing check is the cheap case of an unreadable record. The cost of failing bindings is read on the synthetic notebook.

### Results

A private TypeScript monorepo, 433 records:

| Operation | Median | 95th | Max |
|---|---|---|---|
| check, clean | 215.6 | 274.4 | 298.2 |
| check, failing | 204.0 | 289.4 | 391.1 |
| context, session start | 137.5 | 167.1 | 197.0 |
| context, first touch of a file | 41.0 | 49.3 | 50.3 |
| context, prompt | 41.6 | 49.2 | 51.0 |
| git, last commit of a path | 15.9 | 16.3 | 21.0 |
| git, commits since a commit | 15.8 | 16.4 | 21.1 |
| git, removal of a path | 32.1 | 36.9 | 37.1 |

This repository, 240 records:

| Operation | Median | 95th | Max |
|---|---|---|---|
| check, clean | 35.8 | 42.1 | 42.6 |
| check, failing | 37.9 | 46.0 | 49.8 |
| context, session start | 82.3 | 120.7 | 141.2 |
| context, first touch of a file | 23.0 | 26.6 | 27.0 |
| context, prompt | 22.0 | 26.3 | 27.4 |
| git, last commit of a path | 18.3 | 21.3 | 26.3 |
| git, commits since a commit | 15.9 | 18.7 | 19.1 |
| git, removal of a path | 58.5 | 94.3 | 101.5 |

A synthetic notebook, 4,330 records, 420 files of bound code broken for the failing check. The first row of the failing check is the run before the change described below; every other row is a run of the same program on the same notebook after it.

| Operation | Median | 95th | Max |
|---|---|---|---|
| check, clean | 246.3 | 453.4 | 766.5 |
| check, failing, before the change | 15,246.8 | 24,675.3 | 28,205.8 |
| check, failing | 365.1 | 392.8 | 452.4 |
| context, session start | 251.6 | 260.0 | 271.7 |
| context, first touch of a file | 202.6 | 214.8 | 227.1 |
| context, prompt | 205.4 | 249.5 | 264.7 |
| hook, session start | 251.0 | 273.0 | 277.2 |
| hook, first touch of a file | 205.3 | 332.7 | 365.0 |
| hook, prompt | 205.4 | 474.3 | 636.8 |
| git, last commits of the 420 bound files | 72.9 | 79.9 | 80.7 |
| git, commits since a commit, of the 420 bound files | 33.2 | 36.0 | 40.3 |
| git, removal of a path | 28.8 | 34.0 | 36.7 |

The clean check took 327 milliseconds at the median in the run before the change and 246 in the run after it, and its two halves differ by 39 milliseconds in the run after it. The change does not touch a clean check, so the difference is the machine's from one run to the next, and the rows of the context forms are read with the same margin. A hook costs what the form of `anb context` it runs costs, within that margin.

### Why the failing check took 15 seconds

The failing check grew with the number of broken bindings and not with the number of records. To find the cause, a build of the check was timed with timers around each git subprocess and around each stage of the assessment of the bindings: the check of the bound lines in place, the search of the other files for lines that moved, and the questions to git about the lines found nowhere. One failing check on the synthetic notebook took 16.1 seconds. The build with the timers spent it as follows:

| Stage | Seconds | Share |
|---|---|---|
| git subprocesses: 840 `git log`, two `git ls-files`, two `git rev-parse` | 15.99 | 99% |
| reading the bound files and checking their lines in place, twice | 0.06 | under 1% |
| searching every other file for moved lines, twice | 0.21 | 1% |

Of the 420 broken ranges, the 210 with a line inserted above them were found again in their file. The 210 with their first line changed were found nowhere, and for each of them the check asked git two questions, the commit that last wrote its record and the commits that changed its file since, at about 19 milliseconds a question. The command line also counts the errors `--fix` repairs, and that count assessed every binding a second time, so 210 bindings cost 840 subprocesses.

Since the change, one run of the check assesses the bindings once, for its diagnostics and for the count of repairs together. It reads each bound file once and computes the values of its lines once, for the check in place and for the search at every length. It asks git each of the three questions once for all the bindings that need it: one `git log` for the commits that last wrote the records, one for the commits since each distinct commit among those, and one `git log` with one `git show` for each step of the renames of missing paths. On the synthetic notebook all records were written by one commit, so the failing check asks git two questions instead of 840. The diagnostics are the same, byte for byte, as before the change on this notebook and on a copy of it in which bound files were renamed, renamed twice, deleted, and moved as a directory.

### The deadlines

Two deadlines are set from these numbers.

- A git call is killed after 1 second. The slowest git call measured on the synthetic notebook, over three runs of the program after the change, took 97 milliseconds, the last commits of 420 files in one question, and 1 second is that rounded up to the next whole second, the unit the harnesses write their own timeouts in.
- `anb hook` gives up after 2 seconds: it prints nothing, returns no permission decision and exits 0, so the session goes on without the text. The deadline is 2.4 times the slowest run, 815 milliseconds, that a form of `anb context` took on the synthetic notebook in the run before the change above. Timed directly, the hook's slowest run there took 637 milliseconds, at a prompt; its medians are 251 milliseconds at the session start and 205 at the first touch of a file and at a prompt.

### The 1.8 seconds of the search

The specification gives 1.8 seconds for one pass of the search for moved lines over 506,495 lines with a Python implementation. With the built tool on the monorepo (388,355 lines in 3,513 files) a check in which one bound range has moved inside its file took 297 milliseconds at the median over 30 runs, against 308 for the same check with the range in place: the search of the file itself costs nothing measurable. A check in which the bound file is gone and the range is in another file, found by the search of every file git lists, took 664 milliseconds at the median over 30 runs, 356 more than the clean check, and that figure includes the question to git about the rename.

### What the numbers do not show

- One machine, one disk and one git. The first run of each operation may meet a cold cache, and the slowest run is kept in the table for that reason.
- The synthetic notebook has a tenth of the code of the monorepo, so its failing check understates the search of files and overstates nothing else.
- No index of names and no subdirectories of the archive were built. At 4,330 records the clean check takes under a third of a second, and nothing here shows a need for either.
- On the synthetic notebook a prompt matches no record: each title holds one word that is rare in the notebook, and the prompt rule wants two. The time of the prompt is that of reading the notebook and scoring every record, which a prompt that matches pays as well.
- The failing check of the synthetic notebook asks git about records that one commit wrote. In a notebook written over many commits, the check asks for the commits since each distinct commit among them, one question each.

### Why migrating takes seconds

The numbers of this section, of the search above and of the stages of the failing check were timed by hand with a shell and a small stand-alone script, not by a committed program.

Migrating the monorepo's notebook (437 files) took 4.4 to 6.3 seconds over three runs, of which the plan took 0.08 to 0.26 seconds. The rest is writing: each file is written to a temporary file, synced, renamed, and its directory synced, and on macOS `File::sync_all` flushes to the disk itself. 437 such writes took 5.6 seconds in a stand-alone test with a full flush and 0.55 seconds with a plain `fsync`.

### Reproducing

```sh
cargo build --release -p anb -p latency
target/release/latency --binary target/release/anb --runs 50 --scratch <directory> [--synthetic 4330] [<repository>]...
```

## How many characters one percent of a context window holds

`limits.rules` is one percent of the context window of the smallest model the supported harnesses run by default, written in characters. The characters come from counting the title lines of real rule lists with the vendor's own token counter.

### What was read, on 2026-12-04

| Harness | Default model | Context window |
|---|---|---|
| Claude Code | Opus 5.5 on the paid plans and the API, Sonnet 5.5 on Microsoft Foundry | 1 million tokens |
| Codex | "a recommended model"; the pages name GPT-6.2 Astra, GPT-6.2 Sol and GPT-6.1 Sol | 272,000 tokens for Astra, 500,000 for Sol, by default in Codex |
| Pi | none: the model is the one of the provider the user connects | none |

### Counted

`scripts/measure/rule-limit` counts the title lines of a notebook's rules in characters and in tokens offline, with `o200k_base`, the newest encoding of the tiktoken crate, version 0.12.1. Nothing is sent anywhere.

| Notebook | Rules | Characters | Tokens | Characters a token |
|---|---|---|---|---|
| A private TypeScript monorepo | 11 | 647 | 149 | 4.34 |
| This repository | 23 | 1,251 | 268 | 4.67 |
| A synthetic notebook of 4,330 records | 76 | 2,744 | 689 | 3.98 |

At those ratios one percent of 272,000 tokens is between 10,832 and 12,696 characters.

### Result

The default of `limits.rules` is 10,000 characters, the smaller of two numbers. One percent of the smallest default context window named above is between 10,832 and 12,696 characters by the offline count. Claude Code documents 10,000 characters for the text of one hook, and a session-start text longer than that is cut short. A team's `config.toml` can raise or lower the limit.

Three things the count above could not settle. A real count that put one percent of the smallest window below 10,000 characters would make that number the default.

- Anthropic's counter runs only over the network (`POST /v1/messages/count_tokens`), and nothing was sent. The text to count is the output of `rule-limit --text`, with the model `claude-opus-5-5`.
- The tokenizer of the GPT-6 models is in no counter that runs offline: the tiktoken crate has no entry for them, so `o200k_base` above is an assumption about them.
- Pi names no default model, so the smallest one cannot be named.

## What the wizard's library costs

`anb setup` on a terminal is a wizard drawn by `cliclack` 0.5.7, the prompt library with the largest dependency tree of the four compared for it. The question is what that tree adds to the binary that ships and to the time a release build takes.

### Method

The release binary of `anb` was built twice from the same source: once as it ships, and once with the terminal adapter of the wizard removed, so that `cliclack` and `console`, the terminal crate it draws with, leave the build and nothing else changes. Each variant was built three times, alternating, from an empty target directory with `cargo build --release -p anb --offline`, so every dependency is compiled in each build and no download is timed. The release profile is the one the project ships: link-time optimisation, one code generation unit, symbols stripped.

Date 2026-12-04. Machine: an Apple silicon laptop, macOS 26.6.2, Rust 1.98.0.

### Results

| | With `cliclack` | Without | Difference |
|---|---|---|---|
| Binary size | 4,394,528 bytes | 4,212,176 bytes | 182,352 bytes, 4.3% |
| Clean release build, three runs | 50.6, 52.2, 50.6 s | 46.6, 51.9, 48.9 s | median 50.6 s against 48.9 s |
| Packages in `Cargo.lock` | 176 | 132 | 44 |

The 44 packages are what `cliclack` brings that the rest of the workspace does not already use; a new project with `cliclack` as its one dependency locks 62.

### What the numbers do not show

The build times of the two variants overlap: the slowest build without the library took longer than two of the three with it, so three runs do not separate the 1.7 seconds between the medians from the noise of the machine. An incremental build, which compiles only the changed crate, was not timed.
