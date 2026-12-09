---
title: Matt Pocock's skills
description: 'The notebook in place of every folder that Matt Pocock''s skills keep in a repository: the glossary, the ADRs, the tickets and their spec, from a run of the skills on a small web shop.'
---

[Matt Pocock's skills](https://github.com/mattpocock/skills) are agent skills for planning and building software: a grilling interview that settles a design and writes down its terms and decisions, a spec and its tickets, test-driven implementation, triage and others. The skills name roles, such as "the issue tracker" and "the project's domain glossary", and keep a repository's specifics in folders that their setup skill writes. This page is for a team that works by these skills in its repository, and puts the notebook in place of every one of those folders. It was written from the repository at commit `e4d08bb`, the plugin's version 1.3.2, read on 2026-12-04.

<!-- fixture: pocock-skills -->

## What the skills keep, and the notebook in their place

| The skills keep | In | With agent-notebook |
|---|---|---|
| the glossary | `GLOSSARY.md`, or `GLOSSARY-MAP.md` and one glossary for each context | notes tagged `glossary`, one term each; a context is a second tag |
| architecture decisions | `docs/adr/NNNN-<slug>.md` | decisions bound to the code they decide about, so `check` reports when that code changes |
| rejected ideas | `.out-of-scope/<concept>.md` | decisions tagged `out-of-scope` |
| a spec and its tickets in the local tracker | `.scratch/<feature>/spec.md` and `.scratch/<feature>/issues/<NN>-<slug>.md` | a task for the feature with the spec as its note, and a task for each ticket that names it |
| the triage state, the blockers and the type of a ticket | lines `Status:`, `Blocked by:` and `Type:` in the ticket's file | the declared fields `status`, `blocked-by` and `type` |
| a finished ticket | the line `Status: resolved`, which is not one of the five triage labels | the ticket's task closed with `anb close` and its outcome |
| comments on a ticket | a heading `## Comments` at the end of the file | the task's log |
| a wayfinder map and its tickets | `.scratch/<effort>/map.md` and `.scratch/<effort>/issues/` | a task for the effort, and tasks that name it |
| a handoff between sessions | a file in the temporary directory | a log entry on the task |
| where all of the above lives | `docs/agents/issue-tracker.md`, `docs/agents/triage-labels.md`, `docs/agents/domain.md` and a block in `CLAUDE.md` or `AGENTS.md` | one settings file, and one paragraph for that block which names the notebook as the tracker, the glossary and the decision log |

The table was first made from the skills' text and then corrected by the runs below. The spec became a task of its own with the spec as its note, and the ticket a task that names it. The run without the notebook marked its finished ticket `Status: resolved`, a value from the wayfinder's convention, because the five triage labels have none for a finished ticket. The runs used no second context, no wayfinder, no handoff and no rejected idea, so those rows are from the text alone.

## The runs

Both runs took one feature from an idea to finished code in the same small web shop: an order whose cart total reaches 50.00 ships free, and a smaller order pays 4.99. Each was one headless session of Claude Code 2.1.336 on 2026-12-04, with the project's own settings and none of the user's. The messages went in one after another, and each told the agent that nobody would answer its questions, so that it took its own recommended option wherever a skill asks.

| Step | Message |
|---|---|
| 1 | `/setup-matt-pocock-skills` with local markdown as the tracker, the default labels and one context. The second run skipped it: the paragraph below takes its place |
| 2 | `/grill-with-docs` with the idea |
| 3 | `/to-spec` |
| 4 | `/to-tickets` |
| 5 | `/tdd`, to implement the tickets and update the tracker |

The skills' instructions install them as a plugin, `claude plugin install mattpocock-skills@claude-plugins-official`, or copy them into the project with `npx skills@latest add mattpocock/skills`. The runs installed nothing on the machine: they copied the 27 skills that the plugin's manifest lists from the repository into the project's `.claude/skills/`.

## What was measured

What each run wrote outside `src/`, counted with `git status` after the last message:

| | The skills alone | With the notebook |
|---|---|---|
| Files | `GLOSSARY.md`; `docs/agents/domain.md`, `issue-tracker.md` and `triage-labels.md`; `.scratch/free-shipping/spec.md` and `issues/01-shipping-fee.md`; a block in `CLAUDE.md` | four notes, three of them glossary terms and one the spec; two tasks, both closed |
| Glossary terms | 4, in one file | 3, a note each |
| ADRs | none | none |

Neither run wrote an ADR. The domain-modeling skill offers one only when a decision is hard to reverse, surprising without context and the result of a real trade-off, and in both runs the agent judged the choices easy to reverse. A third message in the second run asked for the ADR by name, `/grill-with-docs` with the reason that the subtotal before the discount had been a real alternative, and the agent wrote it as a decision bound to the function.

## Set up

The skills are installed as their instructions say. The notebook is set up with the settings file below, which the page ships for `extends`. It declares the three fields that the local tracker writes as lines; the values of `status` are the five triage labels:

<!-- output -->
```text
$ cat .claude/skills/setup-matt-pocock-skills/anb.toml
[fields.status]
on = ["task"]
values = ["needs-triage", "needs-info", "ready-for-agent", "ready-for-human", "wontfix"]

[fields.blocked-by]
on = ["task"]

[fields.type]
on = ["task"]
values = ["research", "prototype", "grilling", "task"]
$ anb setup --extends .claude/skills/setup-matt-pocock-skills/anb.toml
       Found .claude/
       Wrote .agent-notebook/config.toml
             min-version = "0.10.0"
             extends = [".claude/skills/setup-matt-pocock-skills/anb.toml"]
             3 fields declared by it: blocked-by, status, type
       Wrote .agent-notebook/.gitignore
       Wrote .claude/settings.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .claude/skills/anb/
       Wrote CLAUDE.md
             the agent-notebook block
```

The settings file sits beside the setup skill, at a path inside the repository, as every extended file must. The paragraph goes into `CLAUDE.md` in place of the block that `/setup-matt-pocock-skills` writes, and the folders `docs/agents/`, `.scratch/` and `.out-of-scope/` are not created:

```markdown
## Agent skills

The issue tracker, the domain glossary and the decision log of this repository are the notebook in `.agent-notebook/`, written with `anb`. A spec is a note of its task (`anb add note --task <task>`), a ticket is a task (`anb add task`) with the fields `status`, `blocked-by` and `type` (`--field status=needs-triage`), whose values are the triage labels, and a comment on a ticket is an entry in its log (`anb log --task <task>`). A glossary term is a note tagged `glossary` (`anb add note <term> --tag glossary`), an ADR is a decision bound to the code it decides about (`anb add decision --path <file>`), and a rejected idea is a decision tagged `out-of-scope`. `anb list --tag glossary` and `anb list decisions` read them; this repository has no `GLOSSARY.md`, `docs/adr/`, `.out-of-scope/`, `.scratch/` or `docs/agents/`.
```

<!-- output -->
```text
$ git add --all
$ git commit --quiet --message "Set up agent-notebook"
```

## What the run left

The fixture repository of this page holds the records and the code that the second run left, committed as they were. The fixture dates them by its own day, 2026-12-01.

<!-- run: cp -R .recorded/. . && git rm -rq .recorded && git add --all && git commit --quiet --message "Free shipping" -->

The glossary is the notes tagged `glossary`:

<!-- output -->
```text
$ anb list --tag glossary
note.cart-total  Cart total
note.free-shipping  Free shipping
note.shipping-fee  Shipping fee
3 records
$ anb show note.cart-total
note.cart-total
  type: note
  file: .agent-notebook/notes/note.cart-total.md
  named by: decision.free-shipping-is-checked-against-the-cart-total-after-the
  named by: note.spec-free-shipping-from-a-cart-total-of-50-00

---
title: Cart total
author: Alice Baker
agent: claude-code
created: 2026-12-01
tags: glossary
---
The price of everything in a cart, line price times quantity, after the discount and without the **Shipping fee**.
_Avoid_: subtotal (the amount before the discount), order total
```

The spec is a note of the feature's task, and the ticket is a task that names the feature's task. Its fields are the ticket's lines, its acceptance criteria are steps, and its log holds the comment the tdd skill wrote and the outcome of `close`:

<!-- output -->
```text
$ anb list tasks --archive
task.charge-a-shipping-fee-below-50-00  Charge a shipping fee below 50.00 (archived)
task.give-the-shipping-fee-for-a-cart-total  Give the shipping fee for a cart total (archived)
2 tasks
$ anb show task.give-the-shipping-fee-for-a-cart-total
task.give-the-shipping-fee-for-a-cart-total
  type: task
  file: .agent-notebook/archive/tasks/task.give-the-shipping-fee-for-a-cart-total.md
  links to: task.charge-a-shipping-fee-below-50-00 (archived)
  links to: note.spec-free-shipping-from-a-cart-total-of-50-00
  named by: task.charge-a-shipping-fee-below-50-00 (archived)

---
title: Give the shipping fee for a cart total
author: Alice Baker
agent: claude-code
assignee: Alice Baker
created: 2026-12-01
task: task.charge-a-shipping-fee-below-50-00
status: ready-for-agent
type: task
links:
  - note.spec-free-shipping-from-a-cart-total-of-50-00
---
## Parent

Charge a shipping fee below 50.00 (task.charge-a-shipping-fee-below-50-00)

## What to build

Given a **Cart total**, the shop can say what the **Shipping fee** is: nothing from 50.00 up (**Free shipping**), 4.99 below that. One function and its test, as the spec describes.

## Acceptance criteria

- [x] `shippingFee(cartTotalCents)` returns 0 for 5000 and 499 for 4999
- [x] One test covers that boundary, and `node --test` passes
- [x] The existing total function is unchanged

## Blocked by

None (can start immediately)
- 2026-12-01 Alice Baker/claude-code: Done test first: the boundary test failed on the missing export, then passed with shippingFee. node --test passes; total is unchanged. Not committed.
- 2026-12-01 Alice Baker/claude-code: done: shippingFee(cartTotalCents) added with its boundary test; node --test passes
```

The ticket kept `status: ready-for-agent` when it was closed: a closed task is in the archive, and no field says so twice. A ticket written with a value outside the five labels is refused, and `--field` selects by a label:

<!-- output -->
```text
$ anb add task "Show the shipping fee on the receipt" --field status=resolved
error[bad-value]: status cannot be "resolved"
--> .agent-notebook/tasks/task.show-the-shipping-fee-on-the-receipt.md:5:9
 = note: expected one of needs-triage, needs-info, ready-for-agent and 2 more
 = help: use one of these values, or add this one to the values of [fields.status] in .agent-notebook/config.toml
$ anb add task "Show the shipping fee on the receipt" --field status=needs-triage --field type=task
       Added task.show-the-shipping-fee-on-the-receipt
             .agent-notebook/tasks/task.show-the-shipping-fee-on-the-receipt.md
             author: Alice Baker (git user.name)
$ anb list tasks --field status=needs-triage
task.show-the-shipping-fee-on-the-receipt  Show the shipping fee on the receipt
1 task
```

## When the code under the ADR changes

The ADR is a decision bound to the three lines of the function:

<!-- output -->
```text
$ anb list decisions
decision.free-shipping-is-checked-against-the-cart-total-after-the  Free shipping is checked against the cart total after the discount
1 decision
$ anb context src/cart.js
agent-notebook: 1 decision is bound to src/cart.js
  decision  decision.free-shipping-is-checked-against-the-cart-total-after-the: Free shipping is checked against the cart total after the discount
Read it before you change what it describes: .agent-notebook/decisions/decision.free-shipping-is-checked-against-the-cart-total-after-the.md
```

Bob Carter lowers the threshold to 40.00 and commits the change.

<!-- run: sed 's/5000/4000/' src/cart.js > cart.js && mv cart.js src/cart.js && git -c user.name="Bob Carter" commit -qam "Lower free shipping to 40.00" -->

The lines are no longer the lines the decision was bound to, and the check fails:

<!-- output -->
```text
$ anb check
error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.free-shipping-is-checked-against-the-cart-total-after-the.md:8:15
  |
7 |   - path: src/cart.js#L10-L12
8 |     checksum: 1c73d8f99ce490ed
  |               ^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: src/cart.js changed in 1 commit since the decision was written: aeaae70 (Bob Carter, 2026-12-01) Lower free shipping to 40.00
  = help: `git diff 425c322 HEAD -- src/cart.js` shows the change
  = help: if the decision still holds, run `anb bind decision.free-shipping-is-checked-against-the-cart-total-after-the 'src/cart.js#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 6 records, 1 binding: 1 error, 0 warnings
```

An ADR in `docs/adr/` stays as it was written when the code under it changes; the decision is reported until it is bound again, edited, superseded or archived.

## What to change

| To get | Change |
|---|---|
| the triage labels of a tracker that names them differently | the `values` of `[fields.status]` in the settings file |
| the records of a feature archived with its task | `close.records = "archive"` in the settings file |
| no texts in sessions, with the records still checked | `anb setup --agent none` |

[Configuration](../reference/configuration.md) lists every setting.

## Undo

`anb setup --remove` takes out the hooks, the reference skill and the block that setup wrote. The paragraph is the team's and is deleted by hand. The records stay in `.agent-notebook/` as Markdown files.
