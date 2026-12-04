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

`scripts/measure/latency` times the release binary and the git queries. A command is timed from the start of its process to its end, with its output thrown away and an empty home directory, so that the machine's own settings and notebooks do not enter the timing. The three forms of `anb context` are the session start, the first touch of a file that a record binds, and a prompt that names a record. The three git queries are the last commit of a path, the commits since a commit and the removal of a path that git once had, each asked through the library the check uses. The failing check runs in a copy of the repository in which every bound range of lines is broken, half by inserting a line above it and half by changing its first line, and in which one record cannot be read.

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

A synthetic notebook, 4,330 records, 420 files of bound code broken for the failing check:

| Operation | Median | 95th | Max |
|---|---|---|---|
| check, clean | 327.4 | 588.1 | 621.4 |
| check, failing | 15,246.8 | 24,675.3 | 28,205.8 |
| context, session start | 317.4 | 394.2 | 791.3 |
| context, first touch of a file | 296.8 | 417.2 | 452.8 |
| context, prompt | 383.1 | 622.7 | 814.9 |
| git, last commit of a path | 26.3 | 39.0 | 78.3 |
| git, commits since a commit | 24.0 | 35.4 | 49.3 |
| git, removal of a path | 37.4 | 44.7 | 48.3 |

Ten times the records cost the clean check about one and a half times as much on the monorepo's notebook, and the context forms two to nine times. The failing check grows with the number of broken bindings and not with the number of records. Of the 420 broken ranges about half only moved and half fail, and the check took 15 seconds, about 36 milliseconds for each, which is near the cost of the three git queries of one binding. The measurement does not separate the moved from the failing, so git as the cause is likely and not shown. No single git call took more than 78 milliseconds.

### The deadlines

The rule is that a deadline is the slowest run measured on the largest notebook, rounded up to the next whole second, the unit the harnesses write their own timeouts in.

- `anb hook` runs the forms of `anb context`. The slowest of them on the synthetic notebook took 815 milliseconds, which gives 1 second.
- A git call. The slowest took 78 milliseconds, which gives 1 second.

The margin of the first is 185 milliseconds, thin for a machine under load. The deadline of a git call is 2 seconds in the code and stays so until the proposal is confirmed.

### The 1.8 seconds of the search

The specification gives 1.8 seconds for one pass of the search for moved lines over 506,495 lines with a Python implementation. With the built tool on the monorepo (388,355 lines in 3,513 files) a check in which one bound range has moved inside its file took 297 milliseconds at the median over 30 runs, against 308 for the same check with the range in place: the search of the file itself costs nothing measurable. A check in which the bound file is gone and the range is in another file, found by the search of every file git lists, took 664 milliseconds at the median over 30 runs, 356 more than the clean check, and that figure includes the question to git about the rename.

### What the numbers do not show

- One machine, one disk and one git. The first run of each operation may meet a cold cache, and the slowest run is kept in the table for that reason.
- The synthetic notebook has a tenth of the code of the monorepo, so its failing check understates the search of files and overstates nothing else.
- No index of names and no subdirectories of the archive were built. At 4,330 records the clean check takes a third of a second, and nothing here shows a need for either.

### Why migrating takes seconds

The numbers of this section and of the search above were timed by hand with a shell and a small stand-alone script, not by a committed program.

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

The measurement does not set the default. Three things are missing, and `limits.rules` stays unset, so the check holds the lines to the 10,000 characters of a Claude Code hook.

- Anthropic's counter runs only over the network (`POST /v1/messages/count_tokens`), and nothing was sent. The text to count is the output of `rule-limit --text`, with the model `claude-opus-5-5`.
- The tokenizer of the GPT-6 models is in no counter that runs offline: the tiktoken crate has no entry for them, so `o200k_base` above is an assumption about them.
- Pi names no default model, so the smallest one cannot be named.

If the ratio of the real counters is near the ones above, one percent of the smallest window named is about 11,000 characters, above the 10,000 of the hook, and the hook's cap would be the bound that binds.
