---
title: Give an agent every rule word for word
description: 'A rule written once loads in full, reason included, in every Claude Code session the moment the agent opens the code it covers.'
---

Uses: Claude Code with any process, set up with `anb setup --agent claude-code --rules native`.

If you work in Claude Code, you can write a rule once in the notebook and have its full text, reason included, loaded into every session the moment the agent opens the code it covers. Claude Code does the loading itself, from its own rules directory, so the agent runs nothing to get it. If you don't use Claude Code, go to [Start with your own process](index.md#start-with-your-own-process) instead.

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
             min-version = "0.30.1", was "0.30.0": an older anb reads this notebook and does not write it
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

Setup links the notebook's rules into `.claude/rules/`, where Claude Code looks for its own rule files. If you already keep a `CLAUDE.md`, setup adds a short block after your text and leaves the rest alone. The other two links in the output are for rules you keep for yourself; [Personal and global notebooks](../documentation/personal-and-global-notebooks.md#claude-code-rules-link) explains them.

## Open `src/deliver.ts`

Ask Claude Code for anything that makes it read `src/deliver.ts`. Right after the read, Claude Code loads the rule's file, and the session has the whole text. To see for yourself, ask the agent to quote any rule it was given about signing. agent-notebook's own hook leaves these rules out, because Claude Code already has them, and it still brings the decisions bound to the file.

## Make it yours

To add a rule of your own, run `anb add rule "<rule>" --path <file> --body "<why>"`. Claude Code loads it in the next session that reads that file. `--path` also takes a pattern such as `'src/**/*.ts'`, and a rule with no `--path` loads at the start of every session. With `--local` the rule is yours alone, and Claude Code loads it through the personal link.

## What your teammates get

A teammate on Claude Code gets the same rule with the same file, because the link comes with the clone. Their first session asks them to run `anb setup` once, which adds the link for personal rules. In Codex and Pi, the hook names the rule the first time the agent works with `src/deliver.ts` or `src/sign.ts`, once one of you has set those agents up and the teammate has reviewed the hooks in Codex or trusted the project in Pi. `anb context` prints the same text in a terminal:

<!-- output -->
```text
$ anb context src/deliver.ts
agent-notebook: 1 rule is bound to src/deliver.ts
  rule      rule.a-request-is-signed-over-the-exact-bytes-sent: A request is signed over the exact bytes sent
Read it before you change or explain what it describes: .agent-notebook/rules/rule.a-request-is-signed-over-the-exact-bytes-sent.md
```

## When we ran it

We asked Claude Code to read `src/deliver.ts` and then to quote, without opening any file, whatever rule it had been given about signing. It quoted the rule word for word and never ran an `anb` command. Claude Code had loaded the rule itself, right after the read.

[Setup](../documentation/setup.md#rules-loaded-by-claude-code) describes the links and how to take them out, and [Recipes](index.md) lists the others.
