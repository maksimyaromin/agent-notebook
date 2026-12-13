---
title: Keep a ticket tracker inside your repository
description: 'If your agent waits on an outside tracker for its tickets, Matt Pocock''s skills on Codex can keep them as tasks in your repository, so the queue is read from local files and a misspelled label is refused.'
---

Uses: Codex with [Matt Pocock's skills](https://github.com/mattpocock/skills), set up with `anb setup --agent codex --extends .agents/skills/setup-matt-pocock-skills/anb.toml`.

If your agent gets its tickets from a tracker outside the repository, such as GitHub issues through a connector, it waits on that tracker for every query. This recipe moves the tickets into the repository as files, so the agent reads its queue from the working tree. If you don't use these skills, go to [Start with your own process](index.md#start-with-your-own-process) instead.

<!-- fixture: webhook-delivery -->

## Declare your labels

Install the skills into `.agents/skills/`, where Codex reads them. They triage tickets with labels such as `needs-triage` and `ready-for-agent`. Declare those labels as the values of a field, in a settings file next to the skills' own setup skill, `.agents/skills/setup-matt-pocock-skills/anb.toml`:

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

Then, with `anb` [installed](../documentation/setup.md#install-anb), set up the notebook for Codex with that file and commit what setup writes:

<!-- output -->
```text
$ anb setup --agent codex --extends .agents/skills/setup-matt-pocock-skills/anb.toml
       Wrote .agent-notebook/config.toml
             min-version = "0.30.1", was "0.30.0": an older anb reads this notebook and does not write it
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

`config.toml` now names your file in `extends`, so the labels change whenever the file does. Codex runs the hooks that setup wrote once you've reviewed them in Codex.

## Tell your agent what to record

The skills' setup skill would write a block of its own into `AGENTS.md`. Paste this there instead, so that every skill writes a ticket as a task in the notebook, with your labels as its fields:

```markdown
## Agent skills

The issue tracker, the domain glossary and the decision log of this repository are the notebook in `.agent-notebook/`, written with `anb`. A spec is a note of its task (`anb add note --task <task>`), a ticket is a task (`anb add task`) with the fields `status`, `blocked-by` and `type` (`--field status=needs-triage`), whose values are the triage labels, and a comment on a ticket is an entry in its log (`anb log --task <task>`).
```

## Write a ticket and read your queue

A ticket is a task whose labels are `--field` values, and Codex writes one the same way you would in a terminal. Tickets you already have in another tracker stay there. To get one into the queue, write it again with the same `anb add task`:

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

The last command is the queue an agent works from: the tickets labelled `ready-for-agent`. `blocked-by` is there for whoever reads the ticket, and the queue lists a ready ticket whether or not something blocks it. A finished ticket is a closed task: `anb close --outcome` records how it ended and moves it to the archive.

## A misspelled label is refused

Mistype a label, and `anb add` refuses the ticket:

<!-- output -->
```text
$ anb add task "Cap the wait at one day" --field status=ready-for-agnet
error[bad-value]: status cannot be "ready-for-agnet"
--> .agent-notebook/tasks/task.cap-the-wait-at-one-day.md:5:9
 = note: expected one of needs-triage, needs-info, ready-for-agent and 2 more
 = help: use one of these values, or add this one to the values of [fields.status] in .agent-notebook/config.toml
```

Nothing is written. A bad label typed straight into a ticket's file gets the same `bad-value` error from `anb check`, so it fails wherever the check runs.

## Make it yours

Change the `values` of `status` to the labels you triage with. You can also declare a field of your own, such as `[fields.area]` with `values = ["api", "dashboard"]`, and name it in the paragraph next to `status`. A field with no `values`, like `blocked-by`, takes any text. To keep the skills' glossary and decision records in the notebook as well, add the rest of the paragraph we used in our run:

```markdown
A glossary term is a note tagged `glossary` (`anb add note <term> --tag glossary`), an ADR is a decision bound to the code it decides about (`anb add decision --path <file>`), and a rejected idea is a decision tagged `out-of-scope`. `anb list --tag glossary` and `anb list decisions` read them; this repository has no `GLOSSARY.md`, `docs/adr/`, `.out-of-scope/`, `.scratch/` or `docs/agents/`.
```

## What your teammates get

The settings file is committed next to the skills, so every teammate's `anb add` refuses the same misspelling and their queue lists the same tickets. A teammate on Codex reviews the project's hooks once. A teammate on Claude Code gets their current ticket in each new session once one of you has run `anb setup --agent claude-code`.

## When we ran it

Codex took the `Retry-After` feature from an idea to code with the skills. It wrote the tickets as tasks labelled `ready-for-agent`, one of them blocked by another, and started, logged and closed each one as it worked. It also recorded a decision during a grilling session. When your agent does that, have it bind the decision to the lines it's about: a decision bound to a whole file still arrives with the file, but the check passes whatever changes inside it, as [Bind a decision to its code](../daily-work/bind-a-decision-to-its-code.md#which-lines-to-bind) shows.

[Records](../documentation/records.md#declared-fields) describes declared fields, and [Recipes](index.md) lists the others.
