---
title: Keep a ticket tracker inside your repository
description: 'If your agent waits on an outside tracker for its tickets, Matt Pocock''s skills on Codex can keep them as tasks in your repository, so the queue is read from local files and a misspelled label is refused.'
---

Uses: [Codex](https://github.com/openai/codex) with [Matt Pocock's skills](https://github.com/mattpocock/skills), set up with `anb setup --agent codex --extends .agents/skills/setup-matt-pocock-skills/anb.toml`.

If your agent reaches its tickets through a tracker outside the repository, such as GitHub issues through a connector, and waits on it for every query, this recipe moves the tickets into the repository as files, so the queue is read from the working tree. If you don't use Matt Pocock's skills, [Start with your own process](index.md#start-with-your-own-process) is your recipe.

<!-- fixture: webhook-delivery -->

## Declare your labels

Install the skills into `.agents/skills/`, where Codex reads them. They triage a ticket with labels such as `needs-triage` and `ready-for-agent`. Save those labels as the values of a field in a settings file beside the skills' setup skill, `.agents/skills/setup-matt-pocock-skills/anb.toml`:

```toml
[fields.status]
on = ["task"]
values = ["needs-triage", "needs-info", "ready-for-agent", "ready-for-human", "wontfix"]

[fields.blocked-by]
on = ["task"]

[fields.type]
on = ["task"]
values = ["research", "prototype", "grilling", "task"]
```

<!-- run: mkdir -p .agents/skills/setup-matt-pocock-skills && printf '[fields.status]\non = ["task"]\nvalues = ["needs-triage", "needs-info", "ready-for-agent", "ready-for-human", "wontfix"]\n\n[fields.blocked-by]\non = ["task"]\n\n[fields.type]\non = ["task"]\nvalues = ["research", "prototype", "grilling", "task"]\n' > .agents/skills/setup-matt-pocock-skills/anb.toml -->

Then, with `anb` installed, set up the notebook for Codex with that file, and commit what it writes:

<!-- output -->
```text
$ anb setup --agent codex --extends .agents/skills/setup-matt-pocock-skills/anb.toml
       Wrote .agent-notebook/config.toml
             extends = [".agents/skills/setup-matt-pocock-skills/anb.toml"]
             3 fields declared by it: blocked-by, status, type
   Unchanged .agent-notebook/.gitignore
       Wrote .codex/hooks.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .agents/skills/anb/
       Wrote AGENTS.md
             the agent-notebook block
```

<!-- run: git add --all && git commit -qm "Set up agent-notebook as the tracker" -->

`config.toml` now names your file in `extends`, so the labels change when the file does. Codex runs the hooks setup wrote once you have reviewed them in Codex.

## Tell your agent what to record

The skills' setup skill would write a block of its own into [`AGENTS.md`](https://agents.md/). Paste this there in its place, so that every skill writes a ticket as a task of the notebook, with your labels as its fields:

```markdown
## Agent skills

The issue tracker, the domain glossary and the decision log of this repository are the notebook in `.agent-notebook/`, written with `anb`. A spec is a note of its task (`anb add note --task <task>`), a ticket is a task (`anb add task`) with the fields `status`, `blocked-by` and `type` (`--field status=needs-triage`), whose values are the triage labels, and a comment on a ticket is an entry in its log (`anb log --task <task>`).
```

## Write a ticket and read your queue

A ticket is a task with its labels as `--field` values, which Codex writes as you would at a terminal. The tickets you already have in another tracker stay there; one you want in the queue is written again with the same `anb add task`:

<!-- output -->
```text
$ anb add task "Honour Retry-After on 429 and 503" --field status=ready-for-agent --field type=task
       Added task.honour-retry-after-on-429-and-503
             .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
             author: Alice Baker (git user.name)
$ anb add task "Show the Retry-After wait on the dashboard" --field status=needs-triage --field type=task --field blocked-by=task.honour-retry-after-on-429-and-503
       Added task.show-the-retry-after-wait-on-the-dashboard
             .agent-notebook/tasks/task.show-the-retry-after-wait-on-the-dashboard.md
             author: Alice Baker (git user.name)
$ anb list tasks --field status=ready-for-agent
task.honour-retry-after-on-429-and-503  Honour Retry-After on 429 and 503
1 task
```

The last command is the queue an agent works from, the tickets labelled `ready-for-agent`. `blocked-by` is there for whoever reads the ticket, and the queue lists a ready ticket whether or not something blocks it. A finished ticket is a closed task: `anb close --outcome` writes how it ended and moves it to the archive.

## A misspelled label is refused

Type a label wrong and `anb add` refuses the ticket:

<!-- output -->
```text
$ anb add task "Cap the wait at one day" --field status=ready-for-agnet
error[bad-value]: status cannot be "ready-for-agnet"
--> .agent-notebook/tasks/task.cap-the-wait-at-one-day.md:5:9
 = note: expected one of needs-triage, needs-info, ready-for-agent and 2 more
 = help: use one of these values, or add this one to the values of [fields.status] in .agent-notebook/config.toml
```

Nothing is written. A label typed into a ticket's file by hand gets the same `bad-value` error from `anb check`, so it fails wherever your team runs the check.

## Make it yours

Change the `values` of `status` to the labels your team triages with, or declare a field of your own, such as `[fields.area]` with `values = ["api", "dashboard"]`, and name it in the paragraph beside `status`. A field with no `values`, like `blocked-by`, takes any text. To keep the skills' glossary and decision records in the notebook too, add the rest of the paragraph our run had:

```markdown
A glossary term is a note tagged `glossary` (`anb add note <term> --tag glossary`), an ADR is a decision bound to the code it decides about (`anb add decision --path <file>`), and a rejected idea is a decision tagged `out-of-scope`. `anb list --tag glossary` and `anb list decisions` read them; this repository has no `GLOSSARY.md`, `docs/adr/`, `.out-of-scope/`, `.scratch/` or `docs/agents/`.
```

## What your teammates get

The settings file is committed beside the skills, so every teammate's `anb add` refuses the same misspelling and their queue lists the same tickets. A teammate on Codex reviews the project's hooks once. A teammate on [Claude Code](https://code.claude.com/docs/en/overview) has their current ticket in each new session once one of you runs `anb setup --agent claude-code`.

## When we ran it

We took the Retry-After feature from an idea to code with Codex and the skills, with nobody answering questions. Codex wrote three tickets as tasks labelled `ready-for-agent`, one of them blocked by another, and started, logged and closed each one as it worked. During grilling it also recorded a decision nobody had asked for, and bound it to two whole files: a decision bound to a whole file comes with that file, but the check passes whatever changes inside it, so a later change to the one-day cap would not fail it. Bind a decision to the lines it is about, as [Bind a decision to its code](../daily-work/bind-a-decision-to-its-code.md) shows. The run is on [Measurements](../sources/measurements.md#runs-on-a-webhook-service).

[Records](../documentation/records.md#fields-a-team-declares) describes declared fields, and [Recipes](index.md) lists the others.
