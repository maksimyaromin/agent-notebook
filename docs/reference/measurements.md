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
