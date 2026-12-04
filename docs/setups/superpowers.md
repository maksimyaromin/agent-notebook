---
title: Superpowers
description: 'Superpowers'' designs and plans as records of the notebook: the design as a note of its task, the plan as the task''s steps, from a run of the plugin on a small web shop.'
---

[Superpowers](https://github.com/obra/superpowers) is a plugin of skills for coding agents: brainstorming a design, writing an implementation plan, executing it test first, and finishing the branch. Two of its skills write files at paths they name: the design and the plan. This page is for a team that works by Superpowers in its repository, and writes both into the notebook instead. It was written from the repository at commit `22f0b46`, version 7.0.2, read on 2026-12-04.

<!-- fixture: superpowers -->

## What Superpowers keeps, and the notebook in its place

| Superpowers keeps | In | With agent-notebook |
|---|---|---|
| a design, from the brainstorming skill | `docs/superpowers/specs/YYYY-MM-DD-<topic>-design.md` | a note with `task` set; what the design decides becomes decisions bound to the code once the code exists |
| an implementation plan, from the writing-plans skill | `docs/superpowers/plans/YYYY-MM-DD-<feature-name>.md`, with a checkbox for each step | a task whose body is the plan, so that its checkboxes are the task's steps |
| progress through a plan | the checkboxes | the same checkboxes in the task, and a log entry at each stop |
| the end of the work | the finishing skill, which merges, opens a pull request, keeps or discards the branch | `anb close` with the outcome, which names what became of the branch |

The plan's skill says that a person's preference for the location of plans overrides its default path, and the design's skill says the same of designs. The paragraph below is that preference.

## The runs

Both runs took one feature from an idea to finished code in the same small web shop: an order whose cart total reaches 50.00 ships free, and a smaller order pays 4.99. Each was one headless session of Claude Code 2.1.336 on 2026-12-04, with the project's own settings and none of the user's, and two messages:

| Step | Message |
|---|---|
| 1 | the idea and "Build it", with the instruction that nobody would answer questions or approve the design and the plan, so that the agent took its own recommended option |
| 2 | continue until the tests pass, then finish the branch by merging it into main locally |

Superpowers' instructions install it from a plugin marketplace, `/plugin install superpowers@claude-plugins-official`. The runs installed nothing: they loaded the plugin from a clone of the repository for the one session, with `claude --plugin-dir`, and its session-start hook ran as it does from a marketplace.

## What was measured

What each run wrote outside `src/`, counted with `git log` after the last message:

| | Superpowers alone | With the notebook |
|---|---|---|
| Design | `docs/superpowers/specs/2026-12-04-free-shipping-design.md` | a note of the task |
| Plan | `docs/superpowers/plans/2026-12-04-free-shipping.md`, six steps | the task, five steps and three log entries |
| Decisions | none | one, bound to the three lines of the function |
| Commits on main | three | five |

In the second run the agent closed the task at the end of the first message, when the branch was kept and not yet merged, and its outcome said so. After the merge in the second message it added a log entry on the closed task. A closed task's log takes entries like an open one.

## Set up

The plugin is installed as its instructions say, and the notebook with the default setup:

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
## Designs and plans

Designs and plans live in the notebook in `.agent-notebook/`, written with `anb`, and not under `docs/superpowers/`. A design from brainstorming is a note of its task (`anb add note "<topic> design" --task <task> --body-file <file>`). An implementation plan is a task whose body is the plan with its checkbox steps (`anb add task "<feature>" --body-file <file>`), made current with `anb start`. When a step is done, check its box in the task's file, and log each stop with `anb log`. What the design decides becomes a decision bound to the code once the code exists (`anb add decision "<decision>" --path <file>`). Finishing the branch ends with `anb close --outcome`.
```

<!-- output -->
```text
$ git add --all
$ git commit --quiet --message "Set up agent-notebook"
```

## What the run left

The fixture repository of this page holds the records and the code that the second run left, committed as they were. The fixture dates them by its own day, 2026-12-01.

<!-- run: cp -R .recorded/. . && git rm -rq .recorded && git add --all && git commit --quiet --message "Free shipping" -->

<!-- output -->
```text
$ anb list --archive
decision.shipping-is-free-from-a-discounted-cart-total-of-50-00-else-4-99  Shipping is free from a discounted cart total of 50.00, else 4.99
note.free-shipping-design  Free shipping design
task.free-shipping  Free shipping (archived)
3 records
```

The design is a note of the task. It holds the approaches the brainstorming skill weighed and the calls the agent made alone:

<!-- output -->
```text
$ anb show note.free-shipping-design
note.free-shipping-design
  type: note
  file: .agent-notebook/notes/note.free-shipping-design.md
  links to: task.free-shipping (archived)

---
title: Free shipping design
author: Alice Baker
agent: claude-code
created: 2026-12-01
task: task.free-shipping
---
Intent: an order whose cart total reaches 50.00 ships free; a smaller order pays 4.99. One function and its test.

Non-goals: configurable rates, checkout wiring.

Approaches:
- A (picked): `shippingCents(totalCents)` in `src/cart.js`; one pure rule, the caller passes the result of `total()`.
- B: take lines and discount and call `total()` inside; ties shipping to the total's calculation.
- C: configurable threshold and fee; not asked for.

Agent's calls, not confirmed by the user (who said to take the recommended option): "cart total" is the total after discount; amounts are integer cents; exactly 5000 ships free.
```

The plan is the task. Its checkboxes are steps: while the task is open, the text a session starts with names the first unchecked step and its position, and `anb start` prints it. Its log is where each stop was written:

<!-- output -->
```text
$ anb show task.free-shipping
task.free-shipping
  type: task
  file: .agent-notebook/archive/tasks/task.free-shipping.md
  records: decision.shipping-is-free-from-a-discounted-cart-total-of-50-00-else-4-99
  records: note.free-shipping-design

---
title: Free shipping
author: Alice Baker
agent: claude-code
assignee: Alice Baker
created: 2026-12-01
---
# Free shipping Implementation Plan

**Goal:** An order whose cart total reaches 50.00 ships free; a smaller order pays 4.99.

**Architecture:** One pure function beside `total()` in `src/cart.js`; the caller passes it the discounted total.

**Tech Stack:** Node ESM, `node --test`.

**Spec:** the design note of this task.

## Global Constraints
- Amounts are integer cents: threshold 5000, fee 499.
- One function and its test.

## Review Focus
- Exactly 5000 ships free; 4999 pays 499 (pinned by the test).
- A total brought under 5000 by a discount pays (the input is the output of `total()`).

### Task 1: shippingCents
**Files:** Modify `src/cart.js`; test `src/cart.test.js`.
**Interfaces:** Produces `shippingCents(totalCents: number): number`.

- [x] Write the failing test: `shippingCents(4999) === 499`, `shippingCents(5000) === 0`, `shippingCents(5001) === 0`
- [x] Run `node --test`; expect FAIL
- [x] Implement `shippingCents`
- [x] Run `node --test`; expect PASS
- [x] Commit
- 2026-12-01 Alice Baker/claude-code: Implemented and tested; awaiting final review
- 2026-12-01 Alice Baker/claude-code: done: shippingCents added and tested on branch free-shipping, kept unmerged; 'after discount' reading awaits the user's confirmation
- 2026-12-01 Alice Baker/claude-code: merging free-shipping into main locally, as the user asked; the 'after discount' reading is still unconfirmed
```

## When the code changes

The decision that the design led to is bound to the function, and an agent that opens the file is shown it first:

<!-- output -->
```text
$ anb context src/cart.js
agent-notebook: 1 decision is bound to src/cart.js
  decision  decision.shipping-is-free-from-a-discounted-cart-total-of-50-00-else-4-99: Shipping is free from a discounted cart total of 50.00, else 4.99
Read it before you change what it describes: .agent-notebook/decisions/decision.shipping-is-free-from-a-discounted-cart-total-of-50-00-else-4-99.md
```

Bob Carter raises the fee to 5.99 and commits the change.

<!-- run: sed 's/499/599/' src/cart.js > cart.js && mv cart.js src/cart.js && git -c user.name="Bob Carter" commit -qam "Raise shipping to 5.99" -->

<!-- output -->
```text
$ anb check
error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.shipping-is-free-from-a-discounted-cart-total-of-50-00-else-4-99.md:9:15
  |
8 |   - path: src/cart.js#L10-L12
9 |     checksum: 1582c6d68885dee6
  |               ^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: src/cart.js changed in 1 commit since the decision was written: 458d532 (Bob Carter, 2026-12-01) Raise shipping to 5.99
  = help: `git diff 278c94a HEAD -- src/cart.js` shows the change
  = help: if the decision still holds, run `anb bind decision.shipping-is-free-from-a-discounted-cart-total-of-50-00-else-4-99 'src/cart.js#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 2 records, 1 binding: 1 error, 0 warnings
```

The design in `docs/superpowers/specs/` would say 4.99 after this commit and nothing would report it. The decision is reported until it is bound again, edited, superseded or archived.

## What to change

| To get | Change |
|---|---|
| more of the plan's log when a session starts | `task.log-entries = 3` in `.agent-notebook/config.toml` |
| the design note archived with its task | `close.records = "archive"` |
| no texts in sessions, with the records still checked | `anb setup --agent none` |

[Configuration](../reference/configuration.md) lists every setting.

## Undo

`anb setup --remove` takes out the hooks, the reference skill and the block that setup wrote. Without the paragraph, Superpowers writes its designs and plans to its own paths again. The records stay in `.agent-notebook/` as Markdown files.
