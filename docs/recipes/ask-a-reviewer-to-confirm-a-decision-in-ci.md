---
title: Ask a reviewer to confirm a decision in CI
description: 'Spec Kit keeps its specs, and the notebook adds rules and decisions bound to the code. The job that anb setup --ci github writes fails a pull request that changes the lines under a decision until someone confirms it.'
---

Uses: Claude Code, Spec Kit, `anb setup --ci github`.

Spec Kit keeps the project's principles in `.specify/memory/constitution.md` and each feature's spec, plan, research and tasks under `specs/`. Those files describe the feature as it was planned. The notebook adds a check that the code under each decision is still the code that was decided about. The job that `anb setup --ci github` writes runs that check on every pull request. When a branch changes the lines under a decision, the job fails, and a reviewer decides whether the decision still holds.

## Set up

Install and initialize [Spec Kit](https://github.com/github/spec-kit) by following its own instructions. Alice Baker sets up the notebook with the CI job and commits the setup:

<!-- fixture: webhook-delivery -->

<!-- output -->
```text
$ anb setup --agent claude-code --ci github
   Unchanged .agent-notebook/config.toml
   Unchanged .agent-notebook/.gitignore
       Wrote .claude/settings.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .claude/skills/anb/
       Wrote CLAUDE.md
             the agent-notebook block
       Wrote .github/workflows/agent-notebook.yml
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
$ git add --all && git commit -qm "Set up agent-notebook"
```

The job checks out the whole history (`fetch-depth: 0`), so the check in CI can name the commit that changed the bound lines, just as it does on a developer's clone. One paragraph in `CLAUDE.md` tells the agent what goes into the notebook:

```markdown
## Spec Kit and the notebook

Spec Kit keeps its files, and the notebook in `.agent-notebook/` adds to them through `anb`. Each article of `.specify/memory/constitution.md` is also a rule of the notebook (`anb add rule "<article>" --body "<its text>"`), so it reaches every session. A feature is a task that links its directory under `specs/` (`anb add task "<feature>" --link specs/<directory>/`), made current with `anb start` when the feature is created. What `plan.md` and `research.md` decide is written as a decision bound to the code that carries it out, once that code exists (`anb add decision "<decision>" --path <file>#L<first>-L<last>`). When the feature is implemented, the task is closed with `anb close --outcome`.
```

## What a Spec Kit run wrote

The run below used Claude Code 2.1.339 and Spec Kit 1.4.9 on 2026-12-08, in a copy of this repository set up as shown above. It was one session with five messages, one for each Spec Kit command: `/speckit-constitution` with three principles (every behaviour has a test run by `node --test`, no dependencies beyond Node.js, a request is signed over the exact bytes sent), `/speckit-specify` with the Retry-After feature, then `/speckit-plan`, `/speckit-tasks` and `/speckit-implement`.

- Spec Kit's files: the constitution and the feature's directory, `specs/001-retry-after-header/`, with its spec, plan, tasks and other files.
- Two rules from the constitution: "Every behaviour has a test run by node --test" and "No dependencies beyond Node.js". The third principle was already a rule in the notebook.
- A task that links the feature's directory. The agent started it and closed it with an outcome.
- The retry decision, bound again to the new lines of `next()` with `anb bind --replace`.
- A new decision, "Retry-After is honoured only on 429 and 503, and never for more than one day", bound to lines 11 to 14 of `src/retry.ts`. Those lines hold the call to the parser. The parser itself, `parseRetryAfter` in `src/retry-after.ts`, is under no decision, so a change to its one-day cap would pass the check.

The final `anb check` found no errors, and 21 of 21 tests passed. The run made no branch and no pull request, so the job's output below is rendered from the binary.

## When a branch confirms nothing

Imke Thornapple commits the Retry-After change on a branch and leaves the retry decision as it was. The job runs this command:

<!-- run: git switch -qc retry-after && git apply "$STEPS/retry-after.patch" && git -c user.name="Imke Thornapple" -c user.email=imke@example.com commit -qam "Honour Retry-After on 429 and 503 responses" -->

<!-- output -->
```text
$ anb check --output-format github; echo "exit $?"
::group::anb check: 1 annotation
::error file=.agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md,line=7,col=15,endColumn=33,title=anb modified::the bound lines have changed%0Asrc/retry.ts changed in 1 commit since the decision was written: b8d4d6a (Imke Thornapple, 2026-12-01) Honour Retry-After on 429 and 503 responses%0A`git diff 1f033db HEAD -- src/retry.ts` shows the change%0Aif the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it
::endgroup::
error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md:7:15
  |
6 |   - path: src/retry.ts#L5-L11
7 |     checksum: "0084667801219880"
  |               ^^^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: src/retry.ts changed in 1 commit since the decision was written: b8d4d6a (Imke Thornapple, 2026-12-01) Honour Retry-After on 429 and 503 responses
  = help: `git diff 1f033db HEAD -- src/retry.ts` shows the change
  = help: if the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 4 records, 3 bindings: 1 error, 0 warnings
exit 1
```

The lines between `::group::` and `::endgroup::` are GitHub workflow commands: one `::error` line for each error. Each line carries the record's file and line, the headline, the note that names the commit and both help lines, with `%0A` standing for a line break. The full report follows, the same report `anb check` prints in a terminal. The command fails, and so does the job. No run of this job on GitHub is recorded, so where GitHub displays the annotation is not shown.

## When a branch binds a decision again

In the Spec Kit run, the agent bound the retry decision again itself. The check then passes, and the confirmation shows up as a change to the record in the pull request's diff. Here it is, run by hand:

<!-- output -->
```text
$ anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L6-L16'
       Bound decision.every-failed-attempt-is-retried-except-a-410
             path: src/retry.ts#L6-L16
             checksum: 1f181b76c3de9ce4
             replaces path: src/retry.ts#L5-L11
$ git diff -- .agent-notebook
diff --git a/.agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md b/.agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
index 61c2416..336d3ef 100644
--- a/.agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
+++ b/.agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
@@ -3,7 +3,7 @@ title: Every failed attempt is retried except a 410
 author: Imke Thornapple
 created: 2026-12-01
 paths:
-  - path: src/retry.ts#L5-L11
-    checksum: "0084667801219880"
+  - path: src/retry.ts#L6-L16
+    checksum: 1f181b76c3de9ce4
 ---
 Every status other than a 2xx and 410 is retried on the backoff, 4xx included, and so is an attempt that got no answer. Customers' endpoints answer 404 and 401 for minutes while they deploy, and a delivery that took those as final lost the event. Only 410 Gone disables the endpoint at once.
$ anb check --output-format github; echo "exit $?"
     Summary 4 records, 3 bindings: no errors
exit 0
```

Two lines of the decision changed: the lines it is bound to and their checksum. Its text didn't change. A reviewer who approves this pull request approves the claim that the decision still holds for the new code, whoever ran the bind.

Whether to bind again, edit, supersede or archive is a judgement, and [When a check fails](../daily-work/when-a-check-fails.md) walks through it. [Reviewing a change](../daily-work/reviewing-a-change.md) explains what a passing check tells a reviewer and what it doesn't. [Check](../documentation/check.md) owns the output formats, the GitLab job and the exit codes.
