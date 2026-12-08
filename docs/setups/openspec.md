---
title: OpenSpec
description: 'What the notebook adds to OpenSpec''s folders: a change as a task, its design as decisions bound to the code, a capability''s code tied to its spec, from a run of OpenSpec on a small web shop.'
---

[OpenSpec](https://github.com/Fission-AI/OpenSpec) is a command-line tool and a set of agent skills for spec-driven development. The specs of the system's capabilities are its source of truth, and each change is proposed, applied and archived in a directory of its own, which updates the specs. This page is for a team that works by OpenSpec in its repository. OpenSpec's tool owns `openspec/`, so the notebook does not take its place. It adds a check that the code under a decision is still the code that was decided about, and the right record in front of the agent when that code is touched. This page was written from version 2.3.0 of the npm package `@fission-ai/openspec` and the repository at commit `7413e41`, read on 2026-12-04.

<!-- fixture: openspec -->

## What OpenSpec keeps, and what the notebook adds

| OpenSpec keeps | In | With agent-notebook |
|---|---|---|
| the specs that are the source of truth | `openspec/specs/<capability>/spec.md` | they stay. A note bound to the code of a capability links to its spec |
| a change | `openspec/changes/<name>/` with `proposal.md`, `design.md`, `tasks.md` and `specs/` | a task that links to the directory; what `design.md` decides is a decision bound to the lines that carry it out |
| finished changes | `openspec/changes/archive/YYYY-MM-DD-<name>/` | the task is closed with its outcome, and its link names the archived directory; OpenSpec's archive keeps its files |

The run below corrected the table in three places:

- A note bound to a whole file is checked for the file's presence, not its text. The check reports a change to the code under a spec through the decisions bound to its lines.
- A capability's spec exists under `openspec/specs/` only after the first change to it is archived. Between apply and archive, `anb check` reported the note's link as `missing-link`, a warning.
- Archiving moves the change's directory, so the task's link moves with it. The agent rewrote the link when it closed the task.

## The runs

Both runs took one feature from an idea to finished code in the same small web shop: an order whose cart total reaches 50.00 ships free, and a smaller order pays 4.99. Each was one headless session of Claude Code 2.1.336 on 2026-12-04, with the project's own settings and none of the user's, and three messages: `/openspec-propose` with the idea, `/openspec-apply-change` and `/openspec-archive-change`.

OpenSpec's instructions install its tool on the machine, with a script, `npm install -g @fission-ai/openspec@latest` or Homebrew, and then run `openspec init`. The runs installed nothing: `npx @fission-ai/openspec@2.3.0 init --tools claude --scope project` wrote `openspec/` and seven skills, in `.agents/skills/` and again in `.claude/skills/`. The skills run `openspec` themselves, so the runs put on the session's `PATH` a two-line `openspec` that runs the same package with `npx`. A first run without it wrote the change's files by hand, said that they had not been validated, and stopped before archiving, as the archive skill says to when `openspec list --json` cannot confirm the tasks.

## What was measured

What each run wrote outside `src/`, counted with `git status` after the last message:

| | OpenSpec alone | With the notebook |
|---|---|---|
| The change, archived | `proposal.md`, `tasks.md`, `specs/shipping/spec.md`, `.openspec.yaml` | the same, and `design.md` |
| Specs | `openspec/specs/shipping/spec.md` | the same |
| Decisions | none | two, bound to the three lines of the function |
| Notes | none | one, bound to `src/cart.js` and linking the spec |
| Tasks | none | one, closed with its outcome |

## Set up

OpenSpec is set up as its instructions say, and the notebook with the default setup:

<!-- output -->
```text
$ anb setup --yes
       Found CLAUDE.md
       Wrote .agent-notebook/config.toml
             min-version = "0.10.0"
       Wrote .agent-notebook/.gitignore
       Wrote .claude/settings.json
             3 hook entries: SessionStart, UserPromptSubmit, PreToolUse
       Wrote .claude/skills/anb/
       Wrote CLAUDE.md
             the agent-notebook block
```

The paragraph goes into `CLAUDE.md`:

```markdown
## OpenSpec and the notebook

OpenSpec keeps its files, and the notebook in `.agent-notebook/` adds to them through `anb`. A change is a task that links its directory (`anb add task "<change>" --link openspec/changes/<name>/`), made current with `anb start` when the change is proposed. What `design.md` decides is a decision bound to the code that carries it out, once that code exists (`anb add decision "<decision>" --path <file>#L<first>-L<last>`). The code of a capability gets a note bound to it that links the capability's spec (`anb add note "<capability>" --path <file> --link openspec/specs/<capability>/spec.md`). When the change is archived, the task is closed with `anb close --outcome`.
```

<!-- output -->
```text
$ git add --all
$ git commit --quiet --message "Set up agent-notebook"
```

## What the run left

The fixture repository of this page holds the records, the code and OpenSpec's files that the second run left, committed as they were. The fixture dates them by its own day, 2026-12-01, and so does the name of the archived change.

<!-- run: cp -R .recorded/. . && git rm -rq .recorded && git add --all && git commit --quiet --message "Free shipping" -->

The capability's code is tied to its spec by a note:

<!-- output -->
```text
$ anb show note.shipping
note.shipping
  type: note
  file: .agent-notebook/notes/note.shipping.md
  bound to: src/cart.js
  links to: task.add-free-shipping (archived)

---
title: shipping
author: Alice Baker
agent: claude-code
created: 2026-12-01
task: task.add-free-shipping
paths:
  - src/cart.js
links:
  - openspec/specs/shipping/spec.md
---
What an order pays for shipping: shipping() in src/cart.js. Its spec is openspec/specs/shipping/spec.md.
```

The change is a closed task that links to the archived directory, and names the records written for it:

<!-- output -->
```text
$ anb show task.add-free-shipping
task.add-free-shipping
  type: task
  file: .agent-notebook/archive/tasks/task.add-free-shipping.md
  records: decision.shipping-is-its-own-function-in-cents-not-part-of-total
  records: decision.the-free-shipping-threshold-applies-to-the-cart-total-after
  records: note.shipping

---
title: add-free-shipping
author: Alice Baker
agent: claude-code
assignee: Alice Baker
created: 2026-12-01
links:
  - openspec/changes/archive/2026-12-01-add-free-shipping/
---
- 2026-12-01 Alice Baker/claude-code: Implemented shipping() and its test; node --test passes (2/2). Decisions and note recorded. Next: review, then archive the change and close this task.
- 2026-12-01 Alice Baker/claude-code: done: shipping() added with its test, spec synced to openspec/specs/shipping, change archived at openspec/changes/archive/2026-12-01-add-free-shipping
```

An agent that opens the file is shown the decisions bound to it, and told of the note:

<!-- output -->
```text
$ anb context src/cart.js
agent-notebook: 2 records are bound to src/cart.js
  decision  decision.shipping-is-its-own-function-in-cents-not-part-of-total: Shipping is its own function in cents, not part of total
  decision  decision.the-free-shipping-threshold-applies-to-the-cart-total-after: The free shipping threshold applies to the cart total after discount
Read them before you change what they describe: .agent-notebook/decisions/decision.shipping-is-its-own-function-in-cents-not-part-of-total.md, .agent-notebook/decisions/decision.the-free-shipping-threshold-applies-to-the-cart-total-after.md
1 note is bound here: `anb list notes --path src/cart.js`
```

## When the code changes

Bob Carter lowers the threshold to 40.00 and commits the change.

<!-- run: sed 's/5000/4000/' src/cart.js > cart.js && mv cart.js src/cart.js && git -c user.name="Bob Carter" commit -qam "Lower free shipping to 40.00" -->

<!-- output -->
```text
$ anb check
error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.shipping-is-its-own-function-in-cents-not-part-of-total.md:9:15
  |
8 |   - path: src/cart.js#L10-L12
9 |     checksum: 1badfc0be145427f
  |               ^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: src/cart.js changed in 1 commit since the decision was written: 263e5f6 (Bob Carter, 2026-12-01) Lower free shipping to 40.00
  = help: `git diff 1b87272 HEAD -- src/cart.js` shows the change
  = help: if the decision still holds, run `anb bind decision.shipping-is-its-own-function-in-cents-not-part-of-total 'src/cart.js#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.the-free-shipping-threshold-applies-to-the-cart-total-after.md:9:15
  |
8 |   - path: src/cart.js#L10-L12
9 |     checksum: 1badfc0be145427f
  |               ^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = help: `git diff 1b87272 HEAD -- src/cart.js` shows the change
  = help: if the decision still holds, run `anb bind decision.the-free-shipping-threshold-applies-to-the-cart-total-after 'src/cart.js#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 3 records, 3 bindings: 2 errors, 0 warnings
```

`openspec/specs/shipping/spec.md` still says 50.00 after this commit. The two decisions are reported until each is bound again, edited, superseded or archived; the note, bound to the whole file, is not.

## What to change

| To get | Change |
|---|---|
| no `missing-link` warning for a spec that the change has not yet archived | `check.allow = ["missing-link"]` |
| the change's decisions and note archived with its task | `close.records = "archive"` |
| no texts in sessions, with the records still checked | `anb setup --agent none` |

[Configuration](../reference/configuration.md) lists every setting.

## Undo

`anb setup --remove` takes out the hooks, the reference skill and the block that setup wrote. The paragraph is the team's and is deleted by hand. OpenSpec's files never moved, and the records stay in `.agent-notebook/` as Markdown files.
