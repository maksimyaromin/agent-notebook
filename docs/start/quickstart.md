---
title: Quickstart
description: 'Install agent-notebook, set it up for Claude Code in a small webhook service, record a rule and a decision, see what a session gets, change the code under the decision, and take the setup out again.'
---

<!-- fixture: webhook-delivery -->

<!-- run: git rm -rq .agent-notebook && git commit -qm "Start without a notebook" -->

This quickstart sets up agent-notebook in a small repository. You'll record a rule and a decision, then see what happens to them: a Claude Code session gets them, a change to the code fails the check, and you confirm the decision against the new code.

The repository is a webhook delivery service in TypeScript. It posts a product's events to customers' URLs, signs every request and retries the ones that fail. Its team works in Claude Code and has no notebook yet. The output below is what the commands printed there. To follow along in a repository of your own, run the same commands with your own files and reasons. You need git and Node.js 20 or later.

## Install

```sh
npm install -g @supolka/agent-notebook
```

The package brings a native binary for your platform. The hooks call `anb` by name, so it has to be on your `PATH`; run `anb --version` to check. [Setup](../documentation/setup.md#install-anb) lists the other ways to install it.

## Set up for Claude Code

`anb setup` works out which agents and which CI a repository uses from the files it finds. This repository has no `CLAUDE.md` and no `.claude/` directory yet, so we name the agent ourselves:

<!-- output -->
```text
$ anb setup --yes --agent claude-code
       Wrote .agent-notebook/config.toml
             min-version = "0.30.1"
       Wrote .agent-notebook/.gitignore
       Wrote .claude/settings.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .claude/skills/anb/
       Wrote CLAUDE.md
             the agent-notebook block
$ git add --all
$ git commit --quiet --message "Set up agent-notebook"
```

`.agent-notebook/` is the notebook. The hook entries are how records reach a session: `SessionStart` runs `anb hook` when a session begins, and `PreToolUse` runs it before Claude Code reads, edits, writes or searches a file, and before each shell command. The hook prints something only the first time in a session that such a call names a file with records bound to it. The block in `CLAUDE.md` tells the agent where the records are.

[Setup](../documentation/setup.md) goes through every file setup writes, the other agents, CI and every option.

## Record a rule and a decision

A rule says how code here has to be written. A decision says why a piece of code is the way it is. The service has one of each, and both are the kind of thing a newcomer gets wrong, because the code doesn't explain them. The rule: every request is signed over the exact bytes sent, so nothing may serialize the payload again after signing. The decision: every failed attempt is retried, 4xx included, except a 410, because customers' endpoints answer 404 while they deploy.

A record bound to code reaches the agent the first time a session works with that code, so we bind each one where it applies. The signing rule goes on `src/deliver.ts` and `src/sign.ts`, and the retry decision on the function that carries it out, `next` in `src/retry.ts`:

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

`add` takes the author from git and names the file after the title. The check uses the checksum to tell when the function has changed; [Bindings](../documentation/bindings.md#what-a-checksum-ignores) explains what it covers and what it ignores.

## See what a session gets

`anb context` prints in a terminal the same texts the hooks print, so you can see what a session gets without starting one:

<!-- output -->
```text
$ anb context
agent-notebook: no current task
$ anb context src/retry.ts
agent-notebook: 1 decision is bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
Read it before you change or explain what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
```

The first command prints what a session gets when it starts. Here that's one line: there's no current task, and only rules without a path are listed at the start.

Both of our records have paths, so they wait until the agent works with their files: reads or changes one with the file tools, points a search at it, or names it in a shell command. The first time that happens to `src/retry.ts`, the hook prints the retry decision, as the second command shows. `src/deliver.ts` brings the signing rule the same way.

A record arrives once per session, and once more after the session is cleared or compacted. [What a session receives](../documentation/what-a-session-receives.md#when-text-arrives) has the details and the limits.

## Change code under a decision

Now Imke Thornapple teaches the retry to honour `Retry-After`: on a 429 or 503 it waits as long as the header asks. Her change lands inside `next`, and she commits it.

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
  = note: src/retry.ts changed in 1 commit since the decision was written: ccdb02d (Imke Thornapple, 2026-12-01) Honour Retry-After on 429 and 503 responses
  = help: `git diff 3b9f3dd HEAD -- src/retry.ts` shows the change
  = help: if the decision still holds, run `anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 2 records, 3 bindings: 1 error, 0 warnings
$ anb context
agent-notebook: no current task

Check: 1 error. Run `anb check`.
```

The check exits with 1 and names the commit that changed the function. From now on the session-start text ends with a line about it, so the next Claude Code session knows the check is failing before it touches any code. [Messages](../documentation/messages.md#modified) lists every form `error[modified]` can take.

## Confirm a decision

The check can't tell whether the decision survived the change. That takes someone reading the two side by side. Here a 404 is still retried on the backoff, a 410 still disables the endpoint, and a 429 or 503 now waits as long as the endpoint asks, so the decision holds. The function now spans lines 6 to 16, and `bind` records that:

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

Had the change made the decision untrue, you would edit the record, supersede it with a new one or archive it instead. [When a check fails](../daily-work/when-a-check-fails.md#bind-edit-supersede-or-archive) walks through that choice.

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

`--remove` takes out what setup installed in Claude Code's files. `CLAUDE.md` held only the block and `.claude/settings.json` only the hook entries, so both files are gone, and so is `.claude/` once it's empty. `git status` now shows `CLAUDE.md`, `.claude/settings.json` and the skill's files as deleted. A file that also holds something of yours loses only setup's part. The records stay in `.agent-notebook/` as plain Markdown that anyone can read, with or without agent-notebook installed.

In a real repository you'd commit the setup and the records instead, and your teammates would get them with their next `git pull`.

## Next steps

- [Bring your team along](../daily-work/bring-your-team-along.md#joining-a-repository-that-has-a-notebook): what each teammate does on their clone.
- [Pick up where you left off](../daily-work/pick-up-where-you-left-off.md): tasks, for the same kind of work.
- [Recipes](../recipes/index.md): this service with other agents and methods.
