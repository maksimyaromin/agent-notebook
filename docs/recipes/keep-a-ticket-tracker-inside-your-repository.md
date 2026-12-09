---
title: Keep a ticket tracker inside your repository
description: 'Matt Pocock''s skills with the notebook as their issue tracker: a ticket is a task, its triage label a declared field, and the queue one anb list. Recorded with Codex.'
---

Recorded with Codex and Matt Pocock's skills. The setting shown is a settings file adopted with `--extends`.

Matt Pocock's skills keep their tickets in their local tracker, one file per ticket with the lines `Status:`, `Blocked by:` and `Type:`. With the notebook as the tracker, a ticket is a task and those three lines are fields that one settings file declares. `anb add` refuses a label the triage scheme does not have, `anb check` reports one written by hand, and the queue an agent takes work from is `anb list tasks --field status=ready-for-agent`.

## Fields of a ticket

The settings file sits beside the skills' setup skill, at a path inside the repository, as every extended file must. The values of `status` are the five triage labels:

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

Setup added one line to the team's `config.toml`, the path in `extends`, so the fields change when the skill's file changes and nobody copies them into `config.toml`. [Settings](../documentation/settings.md) describes `extends`, and [Records](../documentation/records.md) describes declared fields.

The skills themselves are installed as their own instructions say. Codex reads skills from `.agents/skills/`, so the run on this page copied the skills there. A paragraph in `AGENTS.md` takes the place of the block the setup skill would write, and tells every skill where the tracker, the glossary and the decision log are:

```markdown
## Agent skills

The issue tracker, the domain glossary and the decision log of this repository are the notebook in `.agent-notebook/`, written with `anb`. A spec is a note of its task (`anb add note --task <task>`), a ticket is a task (`anb add task`) with the fields `status`, `blocked-by` and `type` (`--field status=needs-triage`), whose values are the triage labels, and a comment on a ticket is an entry in its log (`anb log --task <task>`). A glossary term is a note tagged `glossary` (`anb add note <term> --tag glossary`), an ADR is a decision bound to the code it decides about (`anb add decision --path <file>`), and a rejected idea is a decision tagged `out-of-scope`. `anb list --tag glossary` and `anb list decisions` read them; this repository has no `GLOSSARY.md`, `docs/adr/`, `.out-of-scope/`, `.scratch/` or `docs/agents/`.
```

[Before Codex runs a hook](start-in-one-agent-finish-in-another.md#before-codex-runs-a-hook) covers the review Codex asks for before it runs `.codex/hooks.json`.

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

The five labels have none for a finished ticket. A finished ticket is a closed task: `anb close --outcome` writes how it ended and moves it to the archive, where `anb list tasks --archive` still finds it. [Tasks](../documentation/tasks.md) describes `close`.

## A label written by hand

Alice edits the second ticket's file and writes `triaged`, a label the scheme does not have.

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

The check fails until the file holds one of the five labels, or the label is added to the values in the settings file. [Messages](../documentation/messages.md) lists `bad-value` with its repair.

## A run with Codex

On 2026-12-08, Codex 0.174.0 took the Retry-After feature from an idea to code in this repository, in one session resumed for each step: `grill-with-docs` on the idea, then `to-spec`, `to-tickets` and `tdd`. The first message said that nobody would answer its questions. No message asked for an ADR. No person reviewed the hooks; [Before Codex runs a hook](start-in-one-agent-finish-in-another.md#before-codex-runs-a-hook) says how the run went without that review.

- Codex read the skill each step named from `.agents/skills/`.
- `to-tickets` wrote three tickets as tasks with `status=ready-for-agent` and `type=task`, and the ticket for HTTP dates carries `blocked-by`. `tdd` started each ticket, logged its work and closed it with an outcome, so all three ended in the archive.
- In the grilling step Codex wrote a decision nobody asked for, "Retry-After overrides backoff on 429 and 503", linked to the retry decision and to the note "Delivery and attempt". Its body states a cap of 86,400 seconds. It is bound to `src/retry.ts` and `src/deliver.ts` as whole files, and a binding to a whole file holds while the file exists, so a later change to the cap does not fail the check through this decision. [Bindings](../documentation/bindings.md) gives the forms of a binding and what each one checks.
- It also wrote `GLOSSARY.md`, a file the paragraph says this repository does not have.
- It bound the retry decision again by itself, to `src/retry.ts#L37-L50`, and the last `anb check` of the run passed. No person read the decision before that bind; [When a check fails](../daily-work/when-a-check-fails.md) is about that choice.
