---
title: Try it in one repository
description: 'Install anb, set it up for Claude Code in a small webhook service, write a rule and a decision, change the code under the decision, and take the setup out again.'
---

<!-- fixture: webhook-delivery -->

<!-- run: git rm -rq .agent-notebook && git commit -qm "Start without a notebook" -->

The steps below run in a small webhook delivery service in TypeScript. It posts a product's events to customers' URLs, signs every request and retries the ones that fail. It has no notebook yet, and its team works in Claude Code. Every output below is what the commands printed in it. To try this in a repository of your own, run the same commands with your own files, lines and reasons in place of the service's. You need git and Node.js 20 or later.

## Install

```sh
npm install -g @supolka/agent-notebook
```

The package installs the native binary for your platform. The hooks call `anb` by name, so the binary has to be on `PATH`. `anb --version` shows that it is. [Setup](../documentation/setup.md) lists the other ways to get the binary.

## Set up for Claude Code

`anb setup` looks for the agents and the CI a repository already uses. This one has no `CLAUDE.md` and no `.claude/` directory, so `--agent` names Claude Code:

<!-- output -->
```text
$ anb setup --yes --agent claude-code
       Wrote .agent-notebook/config.toml
             min-version = "0.10.0"
       Wrote .agent-notebook/.gitignore
       Wrote .claude/settings.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .claude/skills/anb/
       Wrote CLAUDE.md
             the agent-notebook block
$ git add --all
$ git commit --quiet --message "Set up agent-notebook"
```

`.agent-notebook/` is the notebook. The SessionStart entry runs `anb hook` when a session starts, and the PreToolUse entry runs it before each Read, Edit or Write. The block in `CLAUDE.md` tells the agent where the records are. [Setup](../documentation/setup.md) explains every file setup writes, the other agents, CI and every option.

## Write a rule and a decision

The service has two things a newcomer would get wrong, and the code doesn't explain either. Each request is signed over the exact bytes sent, so nothing may serialize the payload again after signing. And every failed attempt is retried except a 410, 4xx included, because customers' endpoints answer 404 while they deploy.

The signing rule governs two files, so it is bound to both paths. The retry decision is about one function, the seven lines of `next` in `src/retry.ts`:

<!-- output -->
```text
$ sed -n 5,11p src/retry.ts
export function next(status: number | null, attempt: number, now: Date): Next {
  if (status !== null && status >= 200 && status < 300) return { kind: "done" };
  if (status === 410) return { kind: "disable" };
  if (attempt >= BACKOFF_MINUTES.length) return { kind: "failed" };
  const minutes = BACKOFF_MINUTES[attempt];
  return { kind: "retry", at: new Date(now.getTime() + minutes * 60_000) };
}
$ anb add rule "A request is signed over the exact bytes sent" --path src/deliver.ts --path src/sign.ts --body "deliver.ts signs the body string it sends, and nothing serializes the payload again after signing. A second serialization can order keys or escape characters differently, and every receiver then rejects the signature."
       Added rule.a-request-is-signed-over-the-exact-bytes-sent
             .agent-notebook/rules/rule.a-request-is-signed-over-the-exact-bytes-sent.md
             author: Alice Baker (git user.name)
       Bound src/deliver.ts
       Bound src/sign.ts
$ anb add decision "Every failed attempt is retried except a 410" --path 'src/retry.ts#L5-L11' --body "Every status other than a 2xx and 410 is retried on the backoff, 4xx included, and so is an attempt that got no answer. Customers' endpoints answer 404 and 401 for minutes while they deploy, and a delivery that took those as final lost the event. Only 410 Gone disables the endpoint at once."
       Added decision.every-failed-attempt-is-retried-except-a-410
             .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
             author: Alice Baker (git user.name)
       Bound src/retry.ts#L5-L11
             checksum: 0084667801219880
$ cat .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
---
title: Every failed attempt is retried except a 410
author: Alice Baker
created: 2026-12-01
paths:
  - path: src/retry.ts#L5-L11
    checksum: "0084667801219880"
---
Every status other than a 2xx and 410 is retried on the backoff, 4xx included, and so is an attempt that got no answer. Customers' endpoints answer 404 and 401 for minutes while they deploy, and a delivery that took those as final lost the event. Only 410 Gone disables the endpoint at once.
$ git add --all
$ git commit --quiet --message "Record the signing rule and the retry decision"
```

`add` takes the author from git and names the file after the title. The checksum stands for the text of the seven bound lines. [Bindings](../documentation/bindings.md) says exactly what it covers and what it ignores.

## What Claude Code is told

`anb context` prints in a terminal the same texts the hooks print into a session:

<!-- output -->
```text
$ anb context
agent-notebook: no current task
$ anb context src/retry.ts
agent-notebook: 1 decision is bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
Read it before you change what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
```

A session that starts now gets one line: there is no current task, and the session-start text lists only rules that name no path. Both records here name paths, so they arrive at the first touch instead. The first time the agent reads, edits or writes a file in a session, the PreToolUse hook prints the rules and decisions bound to that file. `src/retry.ts` brings the retry decision, as above, and `src/deliver.ts` brings the signing rule. A record reaches a session once, until the session is cleared or compacted. [What a session receives](../documentation/what-a-session-receives.md) has every moment and its limits.

## Change code under a decision

Imke Thornapple changes the retry so that it waits as long as a 429 or 503 response's `Retry-After` header asks, and commits. Her four new lines land inside `next`.

<!-- run: git apply "$STEPS/retry-after.patch" && git -c user.name="Imke Thornapple" -c user.email=imke@example.com commit -qam "Honour Retry-After on 429 and 503 responses" -->

<!-- output -->
```text
$ anb check
error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md:7:15
  |
6 |   - path: src/retry.ts#L5-L11
7 |     checksum: "0084667801219880"
  |               ^^^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: src/retry.ts changed in 1 commit since the decision was written: 2d4a3c9 (Imke Thornapple, 2026-12-01) Honour Retry-After on 429 and 503 responses
  = help: `git diff f814d77 HEAD -- src/retry.ts` shows the change
  = help: if the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 2 records, 3 bindings: 1 error, 0 warnings
$ anb context
agent-notebook: no current task

Check: 1 error. Run `anb check`.
```

The check exits with 1 and names the commit that changed the lines. The next Claude Code session starts with that last line, so the agent learns that a decision is in question before it touches any code. [Messages](../documentation/messages.md) has every form of `error[modified]`.

## Confirm a decision after a change

Read the change against the decision. A 404 is still retried on the backoff, a 410 still disables the endpoint, and a 429 or 503 now waits as long as the endpoint asks. The decision holds. The function now spans lines 6 to 16, and `bind` records them:

<!-- output -->
```text
$ sed -n 6,16p src/retry.ts
export function next(status: number | null, attempt: number, now: Date, retryAfter: string | null = null): Next {
  if (status !== null && status >= 200 && status < 300) return { kind: "done" };
  if (status === 410) return { kind: "disable" };
  if (attempt >= BACKOFF_MINUTES.length) return { kind: "failed" };
  if ((status === 429 || status === 503) && retryAfter !== null) {
    const at = parseRetryAfter(retryAfter, now);
    if (at !== null) return { kind: "retry", at };
  }
  const minutes = BACKOFF_MINUTES[attempt];
  return { kind: "retry", at: new Date(now.getTime() + minutes * 60_000) };
}
$ anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L6-L16'
       Bound decision.every-failed-attempt-is-retried-except-a-410
             path: src/retry.ts#L6-L16
             checksum: 1f181b76c3de9ce4
             replaces path: src/retry.ts#L5-L11
$ anb check
     Summary 2 records, 3 bindings: no errors
$ git commit --quiet --all --message "Bind the retry decision to its new lines"
```

If the change had made the decision untrue, the record would be edited, replaced by a newer one or archived instead. [When a check fails](../daily-work/when-a-check-fails.md) covers that choice.

## Remove setup and keep records

<!-- output -->
```text
$ anb setup --remove
     Removed .claude/settings.json
             it held only anb's 2 hook entries: SessionStart, PreToolUse
     Removed CLAUDE.md
     Removed .claude/skills/anb/
        Kept .agent-notebook/
```

`--remove` takes out what setup installed in Claude Code's files. `CLAUDE.md` held nothing but the block and `.claude/settings.json` nothing but the hook entries, so both files went, and so did `.claude/`, which the removal left empty. After it, `git status` shows `CLAUDE.md`, `.claude/settings.json` and the skill's files deleted. The records stay in `.agent-notebook/` as Markdown that anyone can read, with or without anb. [Pick up where you left off](../daily-work/pick-up-where-you-left-off.md) adds a task to the same kind of work, and [Recipes](../recipes/index.md) show this service with other agents and methods.
