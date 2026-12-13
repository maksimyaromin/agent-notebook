---
title: Turn your project's principles into rules
description: 'If you plan with Spec Kit, every principle of your constitution becomes a rule that each session starts with, and what a plan decides comes back to whoever opens its code.'
---

Uses: Claude Code with [Spec Kit](https://github.com/github/spec-kit), set up with `anb setup --agent claude-code --ci github`.

If you plan with Spec Kit, a couple of sentences in `CLAUDE.md` are enough to turn your project's principles into rules that every session starts with. What a plan decides is recorded with the code that carries it out, and whoever opens that code next gets it back, in Claude Code or in Codex. If you don't use Spec Kit, go to [Start with your own process](index.md#start-with-your-own-process) instead.

<!-- fixture: webhook-delivery -->

## Set it up

With `anb` [installed](../documentation/setup.md#install-anb), run setup and commit what it writes:

<!-- output -->
```text
$ anb setup --agent claude-code --ci github
       Wrote .agent-notebook/config.toml
             min-version = "0.30.1", was "0.30.0": an older anb reads this notebook and does not write it
   Unchanged .agent-notebook/.gitignore
       Wrote .claude/settings.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .claude/skills/anb/
       Wrote CLAUDE.md
             the agent-notebook block
       Wrote .github/workflows/agent-notebook.yml
```

<!-- run: git add --all && git commit -qm "Set up agent-notebook" -->

If you already keep a `CLAUDE.md`, setup adds its block after your text and leaves the rest alone. The CI job runs `anb check` on every pull request.

## Tell your agent what to record

Spec Kit keeps your project's principles in its constitution, `.specify/memory/constitution.md`, and calls each principle an article. Paste this into `CLAUDE.md`, under the block setup wrote:

```markdown
## Spec Kit and agent-notebook

Each article of `.specify/memory/constitution.md` is also a rule of the notebook (`anb add rule "<article>" --body "<its text>"`), so it reaches every session. What `plan.md` and `research.md` decide is written as a decision bound to the code that carries it out, once that code exists (`anb add decision "<decision>" --path <file>#L<first>-L<last>`).
```

## Bring in your existing constitution

Your constitution was probably written before the notebook existed. Ask once:

```text request
Our constitution was written before we set up the notebook. Bring the notebook up to date with it.
```

<!-- run: anb add rule 'Every Behaviour Has a Test' --body 'Every behaviour MUST be covered by at least one automated test, and the whole suite MUST run with `node --test`. A change that adds or alters behaviour MUST add or update its tests in the same change. No behaviour is considered done while its test is missing or failing. (Constitution Principle I, NON-NEGOTIABLE.) Delivery, signing and retries fail silently in production; tests are the only evidence that they work.' && anb add rule 'No Dependencies Beyond Node.js' --body 'The project MUST use only the Node.js runtime and its built-in modules (for example `node:crypto`, `node:http`, `node:test`, `node:assert`). Third-party packages MUST NOT be added to runtime or test code. Tooling that is not a package dependency is out of scope. (Constitution Principle II.) This keeps the surface small and trusted for code that handles signing secrets.' && git add --all && git commit -qm "Bring the notebook up to date with the constitution" -->

When we sent that, Claude Code recorded each principle as a rule and skipped one the notebook already had. A rule that names no file is listed at the start of every session, so the next session opens like this:

<!-- output -->
```text
$ anb context
agent-notebook: no current task

Rules of this repository (2). Each is a file in .agent-notebook/rules/ that gives its reason.
  Every Behaviour Has a Test
  No Dependencies Beyond Node.js
```

To see it yourself, start a fresh session or run `anb context` in a terminal. The paragraph also covers a principle you add later with `/speckit-constitution`: it becomes a rule too.

## Implement a plan and get its decision back

Go from `/speckit-plan` to `/speckit-implement` the way you always do. Once the code exists, Claude Code records what the plan picked as a decision bound to the lines that carry it out. The first time a later session works with that file, the hook prints the decisions bound to it:

<!-- run: git switch -qc retry-after && git apply "$STEPS/retry-after.patch" && anb bind decision.every-failed-attempt-is-retried-except-a-410 'src/retry.ts#L6-L16' && anb add decision "Retry-After is honoured only on 429 and 503, and never for more than one day" --path 'src/retry.ts#L10-L13' --body "Only 429 and 503 carry a Retry-After that means wait. The wait is capped at one day, so an endpoint that asks for a week still gets its next attempt tomorrow." && git add --all && git commit -qm "Honour Retry-After on 429 and 503 responses" -->

<!-- output -->
```text
$ anb context src/retry.ts
agent-notebook: 2 records are bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
  decision  decision.retry-after-is-honoured-only-on-429-and-503-and-never-for-more: Retry-After is honoured only on 429 and 503, and never for more than one day
Read them before you change or explain what they describe: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md, .agent-notebook/decisions/decision.retry-after-is-honoured-only-on-429-and-503-and-never-for-more.md
```

The second decision is the one from the plan. Say a teammate later asks their agent to honour `Retry-After` on some other status. The agent gets the decision the first time it opens `src/retry.ts`, before it has changed a line. And if a change does rewrite those lines, `anb check` fails until someone confirms the decision with `anb bind` or edits it. The reviewer reads that change to the decision's file next to the code; [Reviewing a change](../daily-work/reviewing-a-change.md#what-a-pass-after-anb-bind-tells-you) and [When a check fails](../daily-work/when-a-check-fails.md#bind-edit-supersede-or-archive) show how each of those goes.

## Make it yours

If your principles live in `CONTRIBUTING.md` or somewhere under `docs/`, put that path in place of `.specify/memory/constitution.md`. If you'd like a task for each feature, so that a session starts with the feature in progress, add this:

```markdown
A feature is a task that links its directory under `specs/` (`anb add task "<feature>" --link specs/<directory>/`), made current with `anb start` when the feature is created. When the feature is implemented, the task is closed with `anb close --outcome`.
```

## What your teammates get

A teammate on Claude Code gets the rules and decisions with your commit, and all they need on their machine is `anb`. For a teammate on Codex, one of you runs this once and commits the result:

<!-- output -->
```text
$ anb setup --agent codex
       Found .github/workflows/agent-notebook.yml
   Unchanged .agent-notebook/config.toml
   Unchanged .agent-notebook/.gitignore
       Wrote .codex/hooks.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .agents/skills/anb/
       Wrote AGENTS.md
             the agent-notebook block
   Unchanged .github/workflows/agent-notebook.yml
```

The teammate reviews the project's hooks in Codex once. From then on their sessions start with the same rules and get the same decisions with `src/retry.ts`. Codex reads `AGENTS.md`, so if they run Spec Kit's commands there too, paste the paragraph into `AGENTS.md` as well.

## When we ran it

Claude Code wrote the rules from the constitution and recorded the plan's decision once the code existed. It also put the header's parser in a file of its own and bound no decision there. A decision arrives with the files it's bound to, so bind it to every place that carries it out, including a helper that the plan's code calls.

[Bind a decision to its code](../daily-work/bind-a-decision-to-its-code.md#bind-every-place-that-makes-it-true) shows how to bind a second place, and [Recipes](index.md) lists the others.
