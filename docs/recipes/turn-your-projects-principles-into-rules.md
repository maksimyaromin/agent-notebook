---
title: Turn your project's principles into rules
description: 'Spec Kit with Claude Code: the agent writes each article of the constitution as a rule that every later session starts with, and binds what the plan decides to the code, so a pull request that changes that code fails until the branch answers for the decision.'
---

Uses: [Claude Code](https://code.claude.com/docs/en/overview), [Spec Kit](https://github.com/github/spec-kit), `anb setup --ci github`.

[Spec Kit](https://github.com/github/spec-kit) writes your project's principles into a constitution, and each plan it makes picks a design. Add a paragraph to `CLAUDE.md` that asks Claude Code to record them, and it writes every principle as a rule of the notebook while it runs `/speckit-constitution`. From then on each session of every teammate starts with those rules. What the plan decides becomes a decision bound to the lines that implement it. When a branch changes those lines, the CI job fails the pull request until the branch says whether the decision still holds, and the reviewer reads that answer in the diff.

## Set up

Install Spec Kit by following its own instructions. Alice Baker sets up the notebook for Claude Code with the CI job and commits the setup:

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

The job runs `anb check` on every pull request. It checks out the whole history, so a failure names the commit that changed a decision's code, the same as on a developer's clone.

Then Alice adds a paragraph to `CLAUDE.md` that tells the agent which of Spec Kit's results go into the notebook, and with which command:

```markdown
## Spec Kit and agent-notebook

Spec Kit keeps its files, and the notebook in `.agent-notebook/` adds to them through `anb`. Each article of `.specify/memory/constitution.md` is also a rule of the notebook (`anb add rule "<article>" --body "<its text>"`), so it reaches every session. A feature is a task that links its directory under `specs/` (`anb add task "<feature>" --link specs/<directory>/`), made current with `anb start` when the feature is created. What `plan.md` and `research.md` decide is written as a decision bound to the code that carries it out, once that code exists (`anb add decision "<decision>" --path <file>#L<first>-L<last>`). When the feature is implemented, the task is closed with `anb close --outcome`.
```

## Principles become rules

When you run `/speckit-constitution`, Spec Kit writes the principles into `.specify/memory/constitution.md`, and in the same step Claude Code adds each article to the notebook as a rule, because the paragraph asks it to. Neither Spec Kit nor agent-notebook writes a record by itself. A rule written this way names no file, so it covers the whole repository, and the session-start hook lists its title in every later session. Here two articles are written as the agent writes them, and `anb context` prints the text the next session starts with:

<!-- output -->
```text
$ anb add rule "Every behaviour has a test run by node --test" --body "Every behaviour of the service has a test, and node --test runs them all."
       Added rule.every-behaviour-has-a-test-run-by-node-test
             .agent-notebook/rules/rule.every-behaviour-has-a-test-run-by-node-test.md
             author: Alice Baker (git user.name)
$ anb add rule "No dependencies beyond Node.js" --body "The service uses only what Node.js ships with."
       Added rule.no-dependencies-beyond-node-js
             .agent-notebook/rules/rule.no-dependencies-beyond-node-js.md
             author: Alice Baker (git user.name)
$ git add --all && git commit --quiet --message "Write the constitution's articles as rules"
$ anb context
agent-notebook: no current task

Rules of this repository (2). Each is a file in .agent-notebook/rules/ that gives its reason.
  Every behaviour has a test run by node --test
  No dependencies beyond Node.js
```

The session gets each rule's title, and the rule's file holds the whole article for when the agent needs it.

## Decisions come back in review

The service already has a decision of the kind a plan makes: every failed attempt is retried except a 410. A decision comes to the agent the first time in a session it works with the file the decision is bound to, so an agent working on `src/retry.ts` gets this one with the file.

### When a branch confirms nothing

Imke Thornapple commits the Retry-After change on a branch and leaves the retry decision as it was. The job runs this command:

<!-- run: git switch -qc retry-after && git apply "$STEPS/retry-after.patch" && git -c user.name="Imke Thornapple" -c user.email=imke@example.com commit -qam "Honour Retry-After on 429 and 503 responses" -->

<!-- output -->
```text
$ anb check --output-format github; echo "exit $?"
::group::anb check: 1 annotation
::error file=.agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md,line=7,col=15,endColumn=33,title=anb modified::the bound lines have changed%0Asrc/retry.ts changed in 1 commit since the decision was written: 0604d4f (Imke Thornapple, 2026-12-01) Honour Retry-After on 429 and 503 responses%0A`git diff 1f033db HEAD -- src/retry.ts` shows the change%0Aif the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it
::endgroup::
error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md:7:15
  |
6 |   - path: src/retry.ts#L5-L11
7 |     checksum: "0084667801219880"
  |               ^^^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: src/retry.ts changed in 1 commit since the decision was written: 0604d4f (Imke Thornapple, 2026-12-01) Honour Retry-After on 429 and 503 responses
  = help: `git diff 1f033db HEAD -- src/retry.ts` shows the change
  = help: if the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 6 records, 3 bindings: 1 error, 0 warnings
exit 1
```

The command exits with 1, so the job fails. The `::error` line is the annotation GitHub reads, and the report after it is the one `anb check` prints in a terminal. [Check](../documentation/check.md#in-ci) describes both.

### When a branch binds a decision again

Imke reads the decision against her change. A 404 is still retried and a 410 still disables the endpoint, so the decision holds. She binds it to the new lines, or her agent does, and the check passes. Her answer shows up in the pull request's diff as a change to the decision's file:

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
     Summary 6 records, 3 bindings: no errors
exit 0
```

Two lines of the decision changed: the lines it's bound to and their checksum. Its text didn't. A reviewer who approves this pull request approves the claim that the decision still holds for the new code, whoever ran the bind, and [Reviewing a change](../daily-work/reviewing-a-change.md#what-a-pass-after-anb-bind-tells-you) shows what to read against that claim. When a change does make a decision untrue, the branch edits, supersedes or archives it instead, and [When a check fails](../daily-work/when-a-check-fails.md) walks through that choice.

## What your team shares

The rules from the constitution, the decisions from the plan and the feature's task are files in `.agent-notebook/`, committed beside Spec Kit's own files. A teammate who pulls gets all of them. Their Claude Code sessions start with the rules once `anb` is installed on their machine, because the hook entries are committed in `.claude/settings.json`. A teammate on [Codex](https://github.com/openai/codex) or [Pi](https://github.com/earendil-works/pi) gets the same rules once `anb setup` has run for that agent and they've done its own step: reviewing the hooks in Codex, or trusting the project in Pi. The CI job is committed too, so it checks every pull request, whoever opens it, and each answer to a decision is a change to the decision's file that the reviewer reads beside the code.

## When we ran it

We gave Claude Code Spec Kit's commands in turn on a copy of the service, from the constitution to the implementation, with the team's paragraph in `CLAUDE.md` and no CI job. Claude Code wrote each principle as a rule, except the one the notebook already held as the signing rule. It made a task for the feature that links its directory under `specs/`, started it, and closed it with an outcome once the feature was in. It bound the retry decision to its new lines and wrote a new decision: Retry-After is honoured only on 429 and 503, and never for more than one day. The check at the end was clean, and every test passed. Then we cloned the result, set the clone up for Codex as a teammate's would be, and asked Codex to honour Retry-After on 408 as well, which the new decision rules out. The session started with the constitution's rules. The first command that named `src/retry.ts` brought both decisions bound to it, and in the same moment Codex ran `anb show` on one of them and `anb context` on the file itself. It made the change, wrote a decision that supersedes the old one, and reworded the retry decision to match and bound it again. The check passed. Both changes to the decisions sat in the working tree, where a reviewer reads them in the pull request's diff. In another clone Codex was asked to add a test for the one-day cap. It read the parser's file, `src/retry-after.ts`, and changed only that file's test, `src/retry-after.test.ts`. No decision is bound to either file, so none came with them, and Codex found the cap's decision by looking, with `anb list` and `anb show`. A session that never works with a decision's file gets the decision only that way, so bind a decision to every place that carries it out: here, the parser's lines as well as the lines of `src/retry.ts` that call it. [Measurements](../sources/measurements.md#runs-on-a-webhook-service) has the runs.

[Check](../documentation/check.md) describes the output formats, the GitLab job and the exit codes. [Bind a decision to its code](../daily-work/bind-a-decision-to-its-code.md) helps you choose the lines a decision covers, and [A webhook service and its notebook](index.md) lists the other recipes.
