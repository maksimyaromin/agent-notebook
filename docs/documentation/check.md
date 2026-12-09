---
title: Check
description: 'What anb check reads, what it reports, its output formats and exit codes, the repairs of --fix, and the check in CI, before a push and at session start.'
---

`anb check` reads every record and every binding of the notebook and compares each binding with the code in the working tree. It prints a report and exits with 1 when an error is left, so a CI job or a pre-push hook fails the same way a failing test does. It uses no model and no network. It asks git's history only for two things: the commit that changed bound lines, and the new name of a file renamed in a commit.

## What check reads

The check reads every file under `.agent-notebook/`, `local/` included. It checks the working set and `local/` whole: the grammar of each file, names, fields against their declarations, references between records, and every binding against the files as they are on disk, uncommitted changes included. In the archive it checks the shape and the name of each file only. An archived binding is frozen, and an archived reference may name a record that has since gone. [Records](records.md) and [Bindings](bindings.md) define what a record and a binding may hold. `anb check --global` checks the global notebook in the home directory, which stands in no repository and binds no code.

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
  = note: src/retry.ts changed in 1 commit since the decision was written: 0d46bab (Imke Thornapple, 2026-12-01) Honour Retry-After on 429 and 503 responses
  = help: `git diff 1f033db HEAD -- src/retry.ts` shows the change
  = help: if the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 4 records, 3 bindings: 1 error, 0 warnings
exit 1
```

The error points at the line of the record that holds the checksum. It names the commits that touched the file since the record was written and prints the `git diff` that shows them. The check cannot tell whether the decision still holds. That is a person's call, and [When a check fails](../daily-work/when-a-check-fails.md) walks through it.

## When a session starts

A session that starts while the check fails is told so in its session-start text, unless `session-start.run-check` is off. The first touch of the file says that the record's lines have changed:

<!-- output -->
```text
$ anb context
agent-notebook: no current task

Check: 1 error. Run `anb check`.
$ anb context src/retry.ts
agent-notebook: 1 decision is bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
    Its lines in src/retry.ts have changed since it was written. Read it as history until it is bound again.
Read it before you change what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
```

## Errors and warnings

Any diagnostic that is not a warning is an error. That covers the three statuses of a binding that fails (`moved`, `modified`, `deleted`), a file that breaks the record grammar, a duplicate name, a reference to a record that does not exist, and the rule titles over `session-start.rules-max-characters`. No setting silences an error.

Five diagnostics are warnings: `missing-mention`, `missing-link`, `shared-branch`, `bad-config` and `version-too-old`. A warning is printed and leaves the exit code at 0. A team that wants one to fail the check lists its code in `check.deny`. A team that does not want one reported lists it in `check.allow`. A code listed in both `check.allow` and `check.deny` is reported as an error. [Messages](messages.md) gives every code with its text and its repair, and [Settings](settings.md) the two lists.

## Output formats

`--output-format` chooses the encoding of the report:

| Format | What it prints |
|---|---|
| `full`, the default | each diagnostic with the record's lines, its notes and its helps, then the summary |
| `concise` | one line per diagnostic, then the summary |
| `json` | one JSON object per diagnostic, then a summary object; `--json` prints the same |
| `sarif` | one SARIF 2.1.0 document |
| `github` | one `::error` or `::warning` workflow command per diagnostic in a group, then the full report |
| `gitlab` | a Code Quality report: a JSON list with one entry per diagnostic |

<!-- output -->
```text
$ anb check --output-format concise; echo "exit $?"
.agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md:7:15: error[modified] the bound lines have changed
     Summary 4 records, 3 bindings: 1 error, 0 warnings
exit 1
$ anb check --output-format github
::group::anb check: 1 annotation
::error file=.agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md,line=7,col=15,endColumn=33,title=anb modified::the bound lines have changed%0Asrc/retry.ts changed in 1 commit since the decision was written: 0d46bab (Imke Thornapple, 2026-12-01) Honour Retry-After on 429 and 503 responses%0A`git diff 1f033db HEAD -- src/retry.ts` shows the change%0Aif the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it
::endgroup::
error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md:7:15
  |
6 |   - path: src/retry.ts#L5-L11
7 |     checksum: "0084667801219880"
  |               ^^^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: src/retry.ts changed in 1 commit since the decision was written: 0d46bab (Imke Thornapple, 2026-12-01) Honour Retry-After on 429 and 503 responses
  = help: `git diff 1f033db HEAD -- src/retry.ts` shows the change
  = help: if the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 4 records, 3 bindings: 1 error, 0 warnings
```

Each `github` annotation and each `gitlab` description carries the headline, the notes and the helps of its diagnostic. With `--output-file <path>`, the chosen format goes into that file, and standard output gets the full report for whoever reads the job's log. [JSON output](json-output.md) describes the fields of the `json` format.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | no error is left; warnings may have been printed |
| 1 | at least one error is left |
| 2 | the check was refused, for example with no notebook in or above the working directory; the refusal goes to standard error |

## Repairs that need no judgment

Some failures have one right answer. When bound lines move to another file, or their line numbers shift inside the file, the check finds the same text and knows where it went. Here the Retry-After commit is taken back and `retry.ts` is renamed:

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

`--fix` makes these repairs and then reports what is left:

- it rewrites a binding whose lines moved to one other place;
- it rewrites line numbers that shifted, which are no error by themselves;
- it rewrites a whole-file binding whose file was renamed in a commit;
- it drops the slash at the end of a pattern;
- it writes the checksum for lines bound without one;
- it archives a record that a newer record supersedes.

The summary line says how many errors `--fix` would repair. A binding to a whole file follows a rename through git's history only once the rename is committed. Until then the check reports the old path as `deleted`. Changed lines, a deleted file and a binding whose lines now stand in several places all wait for a person.

## Commit in a report

To name the commit that changed bound lines, the check asks git for the history of the file since the record was written. A clone with full history answers, and the report carries the commit, its author, its date and the `git diff` line. Without git, or in a shallow clone, the check passes and fails the same way. In place of the commit it prints the note `history is not available here, so the commit is not named` and no `git diff` line. When git is asked and fails to answer, the note reads `history was asked and did not answer, so the commit is not named`.

## In CI

The job `anb setup` writes runs the check on every pull request with the version of anb that wrote it, and it fetches the whole history so that a report names the commit. Here it is with the pre-push hook from `--git-hook`:

<!-- output -->
```text
$ anb setup --agent none --ci github --git-hook
   Unchanged .agent-notebook/config.toml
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
      - run: npx --yes @supolka/agent-notebook@0.10.0 check --output-format github
$ cat .git/hooks/pre-push
#!/bin/sh
# managed-by: anb
exec anb check
```

For GitLab, `anb setup --ci gitlab` writes `.gitlab/agent-notebook.yml`. That job sets `GIT_DEPTH: "0"`, runs `check --output-format gitlab --output-file gl-code-quality-report.json` and keeps the file as a Code Quality report even when the job fails. Setup prints the `include` line that `.gitlab-ci.yml` needs. A job a team writes with a shallow checkout gets the note in place of the commit. [Ask a reviewer to confirm a decision in CI](../recipes/ask-a-reviewer-to-confirm-a-decision-in-ci.md) follows one such pull request.

## Before a push

`anb setup --git-hook` writes `.git/hooks/pre-push`, which runs `anb check`. An error makes it exit with 1, so git refuses the push. The hook belongs to one clone: git does not commit it, and each clone that wants it runs `anb setup --git-hook`. A local clone has full history, so the report names the commit. Where a pre-push hook anb did not write already exists, setup refuses and prints the line to add to it, `anb check || exit 1`. [Hold a push until a person confirms](../recipes/hold-a-push-until-a-person-confirms.md) shows a refused push and the bind that lets it through. [Measurements](../sources/measurements.md#how-long-a-check-a-context-and-a-hook-take) gives how long a check takes on a large notebook.
