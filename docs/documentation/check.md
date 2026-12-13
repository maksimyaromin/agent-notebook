---
title: Check
description: 'What anb check reads and reports, its output formats and exit codes, the repairs of --fix, what it does when git fails, and the check in CI, before a push and at session start.'
---

When someone changes the code under a decision, `anb check` fails wherever it runs: in a terminal, before a push or in CI. It keeps failing until someone binds the decision to the new lines, edits it, supersedes it or archives it. Each of those answers is a change to the record's file, so it shows up in the same pull request as the code.

The check reads every record and every binding in the notebook and compares each binding with the code in the working tree. It prints a report and exits with 1 if an error is left, so a CI job or a pre-push hook fails the way it does on a failing test. It calls no model and uses no network. From git it needs to know which files the repository holds and whether the clone has its full history. It reads the history itself only for a binding that fails, to find which commit last wrote the record and which commits changed the bound file since, or which commit renamed or deleted a path that has gone.

## What check reads

The check reads every file under `.agent-notebook/`, `local/` included. In the working set and in `local/` it checks everything: the grammar of each file, names, fields against their declarations, references between records, and every binding against the files as they are on disk, uncommitted changes included. In the archive it checks only the shape and the name of each file. An archived binding is frozen, and an archived reference may name a record that has since gone. [Records](records.md) and [Bindings](bindings.md) define what a record and a binding may hold.

`anb check --global` checks the global notebook in your home directory, which isn't in any repository and binds no code.

## A failing binding

Imke Thornapple commits the Retry-After change, which rewrites the lines the retry decision is bound to:

<!-- fixture: webhook-delivery -->
<!-- run: git apply "$STEPS/retry-after.patch" && git -c user.name="Imke Thornapple" -c user.email=imke@example.com commit -qam "Honour Retry-After on 429 and 503 responses" -->

<!-- output -->
```text
$ anb check; echo "exit $?"
error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md:7:15
  |
6 |   - path: src/retry.ts#L5-L11
7 |     checksum: "0084667801219880"
  |               ^^^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: src/retry.ts changed in 1 commit since the decision was written: c1032da (Imke Thornapple, 2026-12-01) Honour Retry-After on 429 and 503 responses
  = help: `git diff 45b79c1 HEAD -- src/retry.ts` shows the change
  = help: if the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 4 records, 3 bindings: 1 error, 0 warnings
exit 1
```

The error points at the line of the record that holds the checksum. It names the commits that touched the file since the record was written, and prints the `git diff` command that shows them. The check can't tell whether the decision still holds. Whoever made the change decides that, a person or their agent, and [When a check fails](../daily-work/when-a-check-fails.md#bind-edit-supersede-or-archive) walks through it.

## When a session starts

While the check fails, the start text of every new session says so, unless `session-start.run-check` is off. The first time in the session the agent works with the file, it also learns that the record's lines have changed:

<!-- output -->
```text
$ anb context
agent-notebook: no current task

Check: 1 error. Run `anb check`.
$ anb context src/retry.ts
agent-notebook: 1 decision is bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
    Its lines in src/retry.ts have changed since it was written. Read it as history until it is bound again.
Read it before you change or explain what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
```

## Errors and warnings

Any diagnostic that isn't a warning is an error. That includes each status of a failing binding (`moved`, `modified`, `deleted`), a file that breaks the record grammar, a duplicate name, a reference to a record that doesn't exist, and rule titles over `session-start.rules-max-characters`. No setting silences an error.

These diagnostics are warnings: `missing-mention`, `missing-link`, `shared-branch`, `bad-config`, `version-too-old` and `git-failed-reading`. `anb check` itself never prints the last one, because it refuses when git fails; `anb context` and `anb show` print it.

A warning is printed and leaves the exit code at 0. To make a warning fail the check, list its code in `check.deny`. To stop it being reported, list it in `check.allow`. A code listed in both is reported as an error. [Messages](messages.md#diagnostics) has every code with its text and its repair, and [Settings](settings.md#every-setting) describes both lists.

## Output formats

`--output-format` chooses how the report is encoded:

| Format | What it prints |
|---|---|
| `full`, the default | each diagnostic with the record's lines, its notes and its helps, then the summary |
| `concise` | one line per diagnostic, then the summary |
| `json` | one JSON object per diagnostic, then a summary object; `--json` prints the same |
| `sarif` | one [SARIF](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html) 2.1.0 document |
| `github` | one `::error` or `::warning` workflow command per diagnostic in a group, then the full report |
| `gitlab` | a [GitLab Code Quality](https://docs.gitlab.com/ci/testing/code_quality/) report: a JSON list with one entry per diagnostic |

<!-- output -->
```text
$ anb check --output-format concise; echo "exit $?"
.agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md:7:15: error[modified] the bound lines have changed
     Summary 4 records, 3 bindings: 1 error, 0 warnings
exit 1
$ anb check --output-format github
::group::anb check: 1 annotation
::error file=.agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md,line=7,col=15,endColumn=33,title=anb modified::the bound lines have changed%0Asrc/retry.ts changed in 1 commit since the decision was written: c1032da (Imke Thornapple, 2026-12-01) Honour Retry-After on 429 and 503 responses%0A`git diff 45b79c1 HEAD -- src/retry.ts` shows the change%0Aif the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it
::endgroup::
error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md:7:15
  |
6 |   - path: src/retry.ts#L5-L11
7 |     checksum: "0084667801219880"
  |               ^^^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: src/retry.ts changed in 1 commit since the decision was written: c1032da (Imke Thornapple, 2026-12-01) Honour Retry-After on 429 and 503 responses
  = help: `git diff 45b79c1 HEAD -- src/retry.ts` shows the change
  = help: if the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 4 records, 3 bindings: 1 error, 0 warnings
```

Each `github` annotation and each `gitlab` description contains the headline, the notes and the helps of its diagnostic. With `--output-file <path>`, the chosen format goes into that file and standard output gets the full report, for whoever reads the job's log. [JSON output](json-output.md#check-as-json-and-sarif) describes the fields of the `json` format.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | no error is left; warnings may have been printed |
| 1 | at least one error is left |
| 2 | the check was refused, for example with no notebook in or above the working directory, or because git fails in the repository; the refusal goes to standard error |

## When git fails

The check asks git which files the repository holds, so it can't run without git's answer. If git fails in the repository, on a damaged index for example, or because git isn't on the `PATH`, `anb check` refuses with [git-failed](messages.md#git-failed), quotes git's error line, reports nothing and exits with 2. A pre-push hook then refuses the push and a CI job fails, as they do on an error, and `anb check --fix` repairs nothing. Once `git status` succeeds in the repository again, the check runs as before.

## Repairs that need no judgement

Some failures have one right answer. When bound lines move to another file, or their line numbers shift inside the file, the check finds the same text and knows where it went. Here the Retry-After commit is undone and `retry.ts` is renamed:

<!-- run: git reset --quiet --hard HEAD~1 && git mv src/retry.ts src/backoff.ts -->

<!-- output -->
```text
$ anb check; echo "exit $?"
error[moved]: the bound lines are in another file
 --> .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md:6:11
  |
6 |   - path: src/retry.ts#L5-L11
  |           ^^^^^^^^^^^^^^^^^^^ now src/backoff.ts#L5-L11
  |
  = help: `anb check --fix` rewrites the binding

     Summary 4 records, 3 bindings: 1 error, 0 warnings
             1 error can be fixed with `anb check --fix`
exit 1
$ anb check --fix; echo "exit $?"
       Fixed decision.every-failed-attempt-is-retried-except-a-410
             src/retry.ts#L5-L11 -> src/backoff.ts#L5-L11
     Summary 4 records, 3 bindings: no errors
exit 0
```

`--fix` makes these repairs and then reports what's left:

- it rewrites a binding whose lines moved to one other place;
- it rewrites line numbers that shifted, which are no error by themselves;
- it rewrites a whole-file binding whose file was renamed in a commit;
- it drops the slash at the end of a pattern;
- it writes the checksum for lines bound without one;
- it archives a record that a newer record supersedes.

The summary line says how many errors `--fix` would repair. A binding to a whole file follows a rename through git's history only once the rename is committed; until then, the check reports the old path as `deleted`. Changed lines, a deleted file, and a binding whose lines now appear in several places need someone to decide.

## Commit in a report

To name the commit that changed bound lines, the check asks git for the history of the file since the record was written. In a clone with full history, the report names the commit, its author and its date, and prints the `git diff` line.

In a project that isn't in a git repository, or in a shallow clone, the check passes and fails the same way. In place of the commit it prints the note `history is not available here, so the commit is not named`, and no `git diff` line. If a git command on the history fails or runs out of time, the note reads `a git command on the history failed or timed out; the commit is not named`.

## In CI

The job that `anb setup` writes runs the check on every pull request, with the version of `anb` that wrote the job, and it fetches the whole history so that a report can name the commit. Here it is, together with the pre-push hook from `--git-hook`:

<!-- output -->
```text
$ anb setup --agent none --ci github --git-hook
       Wrote .agent-notebook/config.toml
             min-version = "0.30.1", was "0.30.0": an older anb reads this notebook and does not write it
   Unchanged .agent-notebook/.gitignore
       Wrote .github/workflows/agent-notebook.yml
       Wrote .git/hooks/pre-push
$ cat .github/workflows/agent-notebook.yml
name: agent-notebook
on: [pull_request]
jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
        with:
          fetch-depth: 0
      - run: npx --yes @supolka/agent-notebook@0.30.1 check --output-format github
$ cat .git/hooks/pre-push
#!/bin/sh
# managed-by: anb
exec anb check
```

For GitLab, `anb setup --ci gitlab` writes `.gitlab/agent-notebook.yml`. That job sets `GIT_DEPTH: "0"`, runs `check --output-format gitlab --output-file gl-code-quality-report.json`, and keeps the file as a Code Quality report even when the job fails. Setup prints the `include` line that `.gitlab-ci.yml` needs.

If you write a job yourself with a shallow checkout, its reports have the note in place of the commit. [Output formats](#output-formats) shows what the GitHub job prints for a branch that changes code under a decision.

## Before a push

`anb setup --git-hook` writes `.git/hooks/pre-push`, which runs `anb check`. The hook exits with 1 on an error and with 2 on a refusal, and either way git refuses the push. A local clone has full history, so the report names the commit.

The hook belongs to one clone: git doesn't commit it, so each clone that wants it runs `anb setup --git-hook`. If a pre-push hook that setup didn't write already exists, setup refuses and prints the line to add to it, `anb check || exit 1`.

[Hold a push until a person confirms](../recipes/hold-a-push-until-a-person-confirms.md) shows a refused push and the bind that lets it through. [Measurements](../sources/measurements.md#how-long-a-check-a-context-and-a-hook-take) shows how long a check takes on a large notebook.
