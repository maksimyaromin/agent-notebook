---
title: Spec Kit
description: 'What the notebook adds to Spec Kit''s folders: the constitution as rules in every session, and the decisions of a plan bound to the code and checked, from a run of Spec Kit on a small web shop.'
---

[Spec Kit](https://github.com/github/spec-kit) is a command-line tool and a set of agent skills for spec-driven development: a constitution of the project's principles, then for each feature a specification, a plan, a list of tasks and the implementation. This page is for a team that works by Spec Kit in its repository. Spec Kit's tool owns its folders, `.specify/` and `specs/`, so the notebook does not take their place. It adds what they do not have: a check that the code under a decision is still the code that was decided about, and the right record in front of the agent when that code is touched. This page was written from the repository at commit `2a559c5`, whose tool reports version 1.4.8.dev0, read on 2026-12-04.

<!-- fixture: spec-kit -->

## What Spec Kit keeps, and what the notebook adds

| Spec Kit keeps | In | With agent-notebook |
|---|---|---|
| the constitution | `.specify/memory/constitution.md` | it stays. Each article is also a rule, which reaches every session of every agent |
| a feature's spec, plan, research, data model, contracts and tasks | `specs/<NNN-feature>/` | they stay. The feature is a task that links to the directory, and what `plan.md` and `research.md` decide is written as decisions bound to the code once the code exists |
| the active feature | `.specify/feature.json`, which git ignores | the current task |
| the feature's progress | the checkboxes of `tasks.md` | they stay, and the task's log holds what happened between them |

The run below confirmed the table and added one thing: with the paragraph in `CLAUDE.md`, the tasks skill wrote the notebook's work into `tasks.md` as two tasks of its own: one records the two choices of `research.md` as decisions bound to `src/shipping.js`, and the last closes the feature's task.

## The runs

Both runs took one feature from an idea to finished code in the same small web shop: an order whose cart total reaches 50.00 ships free, and a smaller order pays 4.99. Each was one headless session of Claude Code 2.1.336 on 2026-12-04, with the project's own settings and none of the user's, and five messages, one for each skill of the minimal flow:

| Step | Message |
|---|---|
| 1 | `/speckit-constitution` with three principles: prices are integers in cents, every behaviour has a test run by `node --test`, no dependencies beyond Node.js |
| 2 | `/speckit-specify` with the idea |
| 3 | `/speckit-plan`: plain JavaScript modules under `src/`, tests beside the code |
| 4 | `/speckit-tasks` |
| 5 | `/speckit-implement` |

Spec Kit's instructions install its tool on the machine with `uv tool install specify-cli` and then run `specify init`. The runs installed nothing: they ran the tool once from a clone of the repository with `uvx --from <clone> specify init --here --integration claude --script sh --non-interactive`, which wrote `.specify/` and nine skills under `.claude/skills/`.

## What was measured

What each run wrote outside `src/`, counted with `git status` after the last message:

| | Spec Kit alone | With the notebook |
|---|---|---|
| Spec Kit's files | the constitution; eight files under `specs/001-free-shipping/`; a `.gitignore` | the same |
| Rules | none | three, one for each article |
| Decisions | none; two choices of the plan are written in `research.md` | two, bound to the three lines of the function, each linking `research.md` |
| Tasks | none | one, linking `specs/001-free-shipping/`, closed with its outcome |

## Set up

Spec Kit is set up as its instructions say, and the notebook with the default setup:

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
## Spec Kit and the notebook

Spec Kit keeps its files, and the notebook in `.agent-notebook/` adds to them through `anb`. Each article of `.specify/memory/constitution.md` is also a rule of the notebook (`anb add rule "<article>" --body "<its text>"`), so it reaches every session. A feature is a task that links its directory under `specs/` (`anb add task "<feature>" --link specs/<directory>/`), made current with `anb start` when the feature is created. What `plan.md` and `research.md` decide is written as a decision bound to the code that carries it out, once that code exists (`anb add decision "<decision>" --path <file>#L<first>-L<last>`). When the feature is implemented, the task is closed with `anb close --outcome`.
```

<!-- output -->
```text
$ git add --all
$ git commit --quiet --message "Set up agent-notebook"
```

## What the run left

The fixture repository of this page holds the records, the code and Spec Kit's files that the second run left, committed as they were. The fixture dates them by its own day, 2026-12-01.

<!-- run: cp -R .recorded/. . && git rm -rq .recorded && git add --all && git commit --quiet --message "Free shipping" -->

The constitution's articles reach every session as rules, in every agent that setup installed into:

<!-- output -->
```text
$ anb context
agent-notebook: no current task

Rules of this repository (3). Each is a file in .agent-notebook/rules/ that gives its reason.
  Every behaviour has a test run by node --test
  No dependencies beyond Node.js
  Prices are integer cents
```

The two choices of the plan are decisions bound to the code, and the feature is a closed task that links to its directory:

<!-- output -->
```text
$ anb list decisions
decision.shipping-has-its-own-module-src-shipping-js  Shipping has its own module, src/shipping.js
decision.shippingcents-takes-the-discounted-cart-total-in-cents  shippingCents takes the discounted cart total in cents
2 decisions
$ anb show decision.shippingcents-takes-the-discounted-cart-total-in-cents
decision.shippingcents-takes-the-discounted-cart-total-in-cents
  type: decision
  file: .agent-notebook/decisions/decision.shippingcents-takes-the-discounted-cart-total-in-cents.md
  bound to: src/shipping.js#L1-L3
  links to: task.free-shipping (archived)

---
title: shippingCents takes the discounted cart total in cents
author: Alice Baker
agent: claude-code
created: 2026-12-01
task: task.free-shipping
paths:
  - path: src/shipping.js#L1-L3
    checksum: 1582c6d68885dee6
links:
  - specs/001-free-shipping/research.md
---
It takes what total() returns, so the free shipping threshold (5000 cents) applies after the discount, and shipping does not depend on the shape of cart lines. Below the threshold the charge is 499 cents. Considered taking lines and a discount and calling total(): couples shipping to the cart.
$ anb show task.free-shipping
task.free-shipping
  type: task
  file: .agent-notebook/archive/tasks/task.free-shipping.md
  records: decision.shipping-has-its-own-module-src-shipping-js
  records: decision.shippingcents-takes-the-discounted-cart-total-in-cents

---
title: Free shipping
author: Alice Baker
agent: claude-code
assignee: Alice Baker
created: 2026-12-01
links:
  - specs/001-free-shipping/
---
- 2026-12-01 Alice Baker/claude-code: Planned (specs/001-free-shipping/plan.md). To record as decisions once the code exists, bound to it: shipping lives in its own module src/shipping.js; shippingCents takes the discounted cart total in cents (research.md).
- 2026-12-01 Alice Baker/claude-code: Done: shippingCents in src/shipping.js with its test src/shipping.test.js; node --test passes (3 tests). Nothing calls it yet: adding the charge to an order total was out of scope.
```

## When the code changes

Bob Carter lowers the threshold to 40.00 in `src/shipping.js` and commits the change.

<!-- run: sed 's/5000/4000/' src/shipping.js > shipping.js && mv shipping.js src/shipping.js && git -c user.name="Bob Carter" commit -qam "Lower free shipping to 40.00" -->

<!-- output -->
```text
$ anb check
error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.shipping-has-its-own-module-src-shipping-js.md:9:15
  |
8 |   - path: src/shipping.js#L1-L3
9 |     checksum: 1582c6d68885dee6
  |               ^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = note: src/shipping.js changed in 1 commit since the decision was written: ce5b018 (Bob Carter, 2026-12-01) Lower free shipping to 40.00
  = help: `git diff cafe400 HEAD -- src/shipping.js` shows the change
  = help: if the decision still holds, run `anb bind decision.shipping-has-its-own-module-src-shipping-js 'src/shipping.js#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

error[modified]: the bound lines have changed
 --> .agent-notebook/decisions/decision.shippingcents-takes-the-discounted-cart-total-in-cents.md:9:15
  |
8 |   - path: src/shipping.js#L1-L3
9 |     checksum: 1582c6d68885dee6
  |               ^^^^^^^^^^^^^^^^ no lines in the repository have this checksum
  |
  = help: `git diff cafe400 HEAD -- src/shipping.js` shows the change
  = help: if the decision still holds, run `anb bind decision.shippingcents-takes-the-discounted-cart-total-in-cents 'src/shipping.js#L<first>-L<last>'`; otherwise edit it, supersede it or archive it

     Summary 5 records, 2 bindings: 2 errors, 0 warnings
```

`spec.md` and `plan.md` still say 50.00 after this commit. The two decisions are reported until each is bound again, edited, superseded or archived.

## What to change

| To get | Change |
|---|---|
| the whole text of each article in every Claude Code session, loaded as a rule file | `anb setup --rules native` |
| no rules in the texts the hooks print | `delivery.rules = "off"` |
| the feature's decisions archived with its task | `close.records = "archive"` |

[Configuration](../reference/configuration.md) lists every setting.

## Undo

`anb setup --remove` takes out the hooks, the reference skill and the block that setup wrote. The paragraph is the team's and is deleted by hand. Spec Kit's files never moved, and the records stay in `.agent-notebook/` as Markdown files.
