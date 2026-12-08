---
title: Keep and check
description: 'anb setup --agent none: records kept in one format and checked against the code in CI and before a push, with nothing added to agent sessions.'
---

This page is for a person or a team that wants knowledge kept in one format and checked against the code, and wants nothing added to agent sessions. A person or an agent asks the notebook when they want to know. The repository on this page is a small web shop whose team works with Claude Code and GitHub Actions.

<!-- fixture: shop -->

## Set up

`--agent none` installs nothing into any agent. The check still runs in the CI the repository has, and `--git-hook` runs it before every push from this clone:

<!-- output -->
```text
$ anb setup --agent none --git-hook
       Found .github/workflows/
       Wrote .agent-notebook/config.toml
             min-version = "0.10.0"
       Wrote .agent-notebook/.gitignore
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

With `--ci none` as well, setup writes the two files of the notebook and nothing else. The hook of git belongs to this clone: it is not committed, and each clone that wants it runs `anb setup --git-hook`.

## The files it leaves

| File | What it is |
|---|---|
| `.agent-notebook/config.toml`, `.agent-notebook/.gitignore` | the notebook's settings, and the line that keeps `local/` out of git |
| `.github/workflows/agent-notebook.yml` | a job that fetches every commit and runs `anb check` on every pull request, so that the check names the commit that changed bound lines; with `--ci gitlab`, `.gitlab/agent-notebook.yml`, and setup prints the `include` line to add to `.gitlab-ci.yml` |
| `.git/hooks/pre-push` | with `--git-hook`: `anb check` before every push, in this clone |

## What a session sees

Nothing from anb. Asked, `anb context` answers with what a hook would have delivered. The notebook here holds the decision of the [Quickstart](../start/quickstart.md), bound to the eight lines of `src/cart.js` that carry it out:

<!-- run: anb add decision "Discounts apply to the cart total" --path 'src/cart.js#L1-L8' --body "The discount is computed on the subtotal and rounded once. Rounded on each line, it gains or loses a cent on a long cart." && git add --all && git commit --quiet --message "Record how discounts work" -->

<!-- output -->
```text
$ anb context src/cart.js
agent-notebook: 1 decision is bound to src/cart.js
  decision  decision.discounts-apply-to-the-cart-total: Discounts apply to the cart total
Read it before you change what it describes: .agent-notebook/decisions/decision.discounts-apply-to-the-cart-total.md
```

## The check

Bob Carter renames the subtotal in `src/cart.js` and commits the change.

<!-- run: sed 's/subtotal/sum/g' src/cart.js > cart.js && mv cart.js src/cart.js && git -c user.name="Bob Carter" commit -qam "Call the subtotal a sum" -->

The lines under the decision are no longer the lines it was bound to, so the check fails with exit code 1, in CI on the pull request and before the push. On the pull request, each error is an annotation of the record's line that names the commit, and the job log shows the full report:

<!-- output -->
```text
$ anb check; echo "exit $?"
error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.discounts-apply-to-the-cart-total.md:7:15
  |
6 |   - path: src/cart.js#L1-L8
7 |     checksum: 08899d16d90d992e
  |               ^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: src/cart.js changed in 1 commit since the decision was written: d832741 (Bob Carter, 2026-12-01) Call the subtotal a sum
  = help: `git diff 5a3480f HEAD -- src/cart.js` shows the change
  = help: if the decision still holds, run `anb bind decision.discounts-apply-to-the-cart-total 'src/cart.js#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 1 record, 1 binding: 1 error, 0 warnings
exit 1
```

## What was measured

On a synthetic notebook of 4,330 records, a clean `anb check` took 246 milliseconds at the median and a check with 420 broken bindings 365. On a private TypeScript monorepo with 433 records, a clean check took 216 milliseconds ([Measurements](../reference/measurements.md#how-long-the-check-and-the-context-take)).

## One setting at a time

| To get | Change |
|---|---|
| no check in CI | `anb setup --agent none --ci none`, which leaves the workflow written before; `anb setup --remove` takes it out |
| the check in GitLab CI | `anb setup --agent none --ci gitlab` |
| a job that fetches one commit | `fetch-depth: 1` in place of `fetch-depth: 0`: the check passes and fails alike, and each diagnostic says that the commit is not named |
| a job that fetches no file contents of past commits | `filter: blob:none` beside `fetch-depth: 0`: the report is the same, and the check fetches the files a rename needs while it runs |
| a warning that fails the check | its code in `check.deny` in `config.toml` |
| a warning that is not reported | its code in `check.allow` in `config.toml` |
| the texts in agent sessions | `anb setup`, or `anb setup --agent <agent>` |

## Undo

<!-- output -->
```text
$ anb setup --remove
     Removed .github/workflows/agent-notebook.yml
     Removed .git/hooks/pre-push
        Kept .agent-notebook/
```

`--remove` takes out the CI job and the hook of git, and leaves the records. Deleting `.agent-notebook/` removes the notebook.
