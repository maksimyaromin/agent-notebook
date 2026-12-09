---
title: Give an agent every rule word for word
description: 'A rule written once loads whole, reason included, in every Claude Code session the moment the agent opens the code it covers.'
---

Uses: Claude Code with any process, set up with `anb setup --agent claude-code --rules native`.

If you work in Claude Code, a rule you write once in the notebook loads whole, reason included, in every session, yours or a teammate's, the moment the agent opens the code it covers. Claude Code does the loading itself, from its own rules directory, so the agent runs nothing to get it. If you don't use Claude Code, [Start with your own process](index.md#start-with-your-own-process) is your recipe.

<!-- fixture: webhook-delivery -->

## Start from a rule and its files

The service's rule names the files it covers in `paths`, and its body says why:

<!-- output -->
```text
$ cat .agent-notebook/rules/rule.a-request-is-signed-over-the-exact-bytes-sent.md
---
title: A request is signed over the exact bytes sent
author: Imke Thornapple
created: 2026-12-01
paths:
  - src/deliver.ts
  - src/sign.ts
---
deliver.ts signs the body string it sends, and nothing serializes the payload again after signing. A second serialization can order keys or escape characters differently, and every receiver then rejects the signature.
```

## Set it up

Run setup and commit what it writes:

<!-- run: touch ~/.claude.json -->

<!-- output -->
```text
$ anb setup --agent claude-code --rules native
       Wrote .agent-notebook/config.toml
             delivery.rules = "native"
   Unchanged .agent-notebook/.gitignore
       Wrote .claude/settings.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .claude/skills/anb/
       Wrote CLAUDE.md
             the agent-notebook block
      Linked .claude/rules/agent-notebook -> ../../.agent-notebook/rules
             1 rule with paths: Claude Code loads each with the files it names
      Linked .claude/rules/agent-notebook-local -> ../../.agent-notebook/local/rules
             no personal rules yet
       Wrote .git/info/exclude
             1 line: /.claude/rules/agent-notebook-local
      Linked ~/.claude/rules/agent-notebook -> ~/.agent-notebook/rules
             no rules yet
```

Setup links the notebook's rules into `.claude/rules/`, where Claude Code looks for rules of its own. In a `CLAUDE.md` you already keep, setup adds a short block after your text and leaves the rest alone. The other two links are for rules you keep for yourself ([Personal and global notebooks](../documentation/personal-and-global-notebooks.md#claude-code-rules-link)).

## Open `src/deliver.ts`

Ask Claude Code for anything that makes it read `src/deliver.ts`. Right after the read, Claude Code loads the rule's file, and the session has its whole text. To see it, ask the agent to quote any rule it was given about signing. agent-notebook's own hook leaves these rules out, since Claude Code already has them, and still brings the decisions bound to the file.

## Make it yours

To write a rule of your own, run `anb add rule "<rule>" --path <file> --body "<why>"`, and Claude Code loads it in the next session that reads that file. A `--path` can be a pattern such as `'src/**/*.ts'`, and a rule with no `--path` loads at the start of every session. With `--local` the rule is yours alone, and Claude Code loads it through the personal link.

## What your teammates get

A teammate on Claude Code loads the same rule with the same file, because the link comes with the clone; their first session asks them to run `anb setup` once, for the link to personal rules. In Codex and Pi, once one of you has set them up and the teammate has reviewed the hooks in Codex or trusted the project in Pi, the hook names the rule the first time the agent works with `src/deliver.ts` or `src/sign.ts`. `anb context` prints the same text at a terminal:

<!-- output -->
```text
$ anb context src/deliver.ts
agent-notebook: 1 rule is bound to src/deliver.ts
  rule      rule.a-request-is-signed-over-the-exact-bytes-sent: A request is signed over the exact bytes sent
Read it before you change what it describes: .agent-notebook/rules/rule.a-request-is-signed-over-the-exact-bytes-sent.md
```

## When we ran it

We asked Claude Code to read `src/deliver.ts` and then to quote, without opening a file, any rule it had been given about signing. It quoted the rule word for word and ran no `anb` command: Claude Code had loaded the rule itself, right after the read.

[Setup](../documentation/setup.md#rules-loaded-by-claude-code) describes the links and how to take them out, and [Recipes](index.md) lists the others.
