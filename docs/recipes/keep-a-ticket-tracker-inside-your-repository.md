---
title: Keep a ticket tracker inside your repository
description: 'Matt Pocock''s skills with Codex, and the notebook as their tracker: each ticket is a task with its triage label, one settings file declares the labels for the whole team, and the queue an agent works from is one list command.'
---

Uses: [Codex](https://github.com/openai/codex), [Matt Pocock's skills](https://github.com/mattpocock/skills), `anb setup --extends`.

[Matt Pocock's skills](https://github.com/mattpocock/skills) take an idea through grilling, a spec and tickets to code written test first, and they keep the tickets in a tracker. That tracker can be the notebook in your repository. Add a paragraph to [`AGENTS.md`](https://agents.md/) that says so, and Codex writes each ticket as a task with its triage label, logs its work on the ticket and closes it when the work is done. What grilling decides becomes a decision bound to the code. One settings file declares the labels for the whole team: `anb add` refuses a label the scheme doesn't have, and `anb check` reports one written by hand. The queue of work for an agent is one command, `anb list tasks --field status=ready-for-agent`.

## Fields of a ticket

The settings file sits beside the skills' setup skill, at a path inside the repository, as every extended file must. Its values of `status` are the five triage labels:

<!-- fixture: webhook-delivery -->
<!-- run: mkdir -p .agents/skills/setup-matt-pocock-skills && printf '[fields.status]\non = ["task"]\nvalues = ["needs-triage", "needs-info", "ready-for-agent", "ready-for-human", "wontfix"]\n\n[fields.blocked-by]\non = ["task"]\n\n[fields.type]\non = ["task"]\nvalues = ["research", "prototype", "grilling", "task"]\n' > .agents/skills/setup-matt-pocock-skills/anb.toml -->

<!-- output -->
```text
$ cat .agents/skills/setup-matt-pocock-skills/anb.toml
[fields.status]
on = ["task"]
values = ["needs-triage", "needs-info", "ready-for-agent", "ready-for-human", "wontfix"]

[fields.blocked-by]
on = ["task"]

[fields.type]
on = ["task"]
values = ["research", "prototype", "grilling", "task"]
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
$ git add --all
$ git commit --quiet --message "Set up agent-notebook as the tracker"
```

Setup added one line to the team's `config.toml`, the path in `extends`, so the fields change when the skill's file changes and nobody copies them into `config.toml`. [Settings](../documentation/settings.md#extended-files) describes `extends`, and [Records](../documentation/records.md#fields-a-team-declares) describes declared fields.

Install the skills as their own instructions say. Codex reads skills from `.agents/skills/`, so they go there. A paragraph in `AGENTS.md` takes the place of the block the setup skill would write. It tells every skill that the tracker, the glossary and the decision log are the notebook, and which command writes each:

```markdown
## Agent skills

The issue tracker, the domain glossary and the decision log of this repository are the notebook in `.agent-notebook/`, written with `anb`. A spec is a note of its task (`anb add note --task <task>`), a ticket is a task (`anb add task`) with the fields `status`, `blocked-by` and `type` (`--field status=needs-triage`), whose values are the triage labels, and a comment on a ticket is an entry in its log (`anb log --task <task>`). A glossary term is a note tagged `glossary` (`anb add note <term> --tag glossary`), an ADR is a decision bound to the code it decides about (`anb add decision --path <file>`), and a rejected idea is a decision tagged `out-of-scope`. `anb list --tag glossary` and `anb list decisions` read them; this repository has no `GLOSSARY.md`, `docs/adr/`, `.out-of-scope/`, `.scratch/` or `docs/agents/`.
```

Codex runs the hooks in `.codex/hooks.json` once a person has reviewed them, and [Before Codex runs a hook](start-in-one-agent-finish-in-another.md#before-codex-runs-a-hook) covers that review.

## A ticket and its queue

A ticket is a task, and its labels are `--field` values. A value outside the declared ones is refused, and no file is written:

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
$ anb add task "Cap the wait at one day" --field status=resolved
error[bad-value]: status cannot be "resolved"
--> .agent-notebook/tasks/task.cap-the-wait-at-one-day.md:5:9
 = note: expected one of needs-triage, needs-info, ready-for-agent and 2 more
 = help: use one of these values, or add this one to the values of [fields.status] in .agent-notebook/config.toml
$ anb list tasks --field status=ready-for-agent
task.honour-retry-after-on-429-and-503  Honour Retry-After on 429 and 503
1 task
```

`blocked-by` records which ticket holds this one up, for a person or an agent to read. agent-notebook doesn't schedule by it: the queue above lists a ready ticket whether or not something blocks it. The labels have none for a finished ticket, because a finished ticket is a closed task: `anb close --outcome` writes how it ended and moves it to the archive, where `anb list tasks --archive` still finds it. [Tasks](../documentation/tasks.md#closing-a-task) describes `close`.

## A label written by hand

Alice edits the second ticket's file and writes `triaged`, a label the scheme doesn't have.

<!-- run: perl -pi -e 's/^status: needs-triage/status: triaged/' .agent-notebook/tasks/task.show-the-retry-after-wait-on-the-dashboard.md -->

<!-- output -->
```text
$ anb check
error[bad-value]: status cannot be "triaged"
 --> .agent-notebook/tasks/task.show-the-retry-after-wait-on-the-dashboard.md:5:9
  |
5 | status: triaged
  |         ^^^^^^^ expected one of needs-triage, needs-info, ready-for-agent and 2 more
  |
  = help: use one of these values, or add this one to the values of [fields.status] in .agent-notebook/config.toml

     Summary 6 records, 3 bindings: 1 error, 0 warnings
```

The check fails until the file holds a declared label, or the label is added to the values in the settings file. [Messages](../documentation/messages.md) lists `bad-value` with its repair.

## What your team shares

The settings file is committed beside the skills, so every clone triages with the same labels, and `anb check` reports a ticket edited by hand with any other label, wherever the check runs. The tickets, their logs and the decisions are files in `.agent-notebook/`, so a branch's tickets are committed with its code, and a change to a ticket shows up in the pull request's diff next to the code it's about.

## When we ran it

We took the Retry-After feature from an idea to code with Codex and the skills on a copy of the service, one skill at a time, with nobody there to answer questions. Codex wrote the tickets as tasks with the triage labels, and the ticket for HTTP dates names the ticket it waits for in `blocked-by`. Under the `tdd` skill it started each ticket, logged its work and closed it with an outcome, so every ticket ended in the archive. During grilling it also wrote a decision nobody had asked for, that Retry-After overrides the backoff on 429 and 503, and linked it to the retry decision. It bound that decision to two files as wholes. A whole-file binding follows the file through a rename and ignores what's in it, so a later change to the one-day cap passes the check. Bind a decision to lines when it's about what the code does, as [Bind a decision to its code](../daily-work/bind-a-decision-to-its-code.md) explains. [Measurements](../sources/measurements.md#runs-on-a-webhook-service) has the run.

[Bindings](../documentation/bindings.md) gives the forms of a binding and what each one checks, and [A webhook service and its notebook](index.md) lists the other recipes.
