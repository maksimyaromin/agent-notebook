---
title: Give an agent every rule word for word
description: 'Claude Code loads the whole text of a team rule when the agent reads a file the rule covers, because setup links the notebook''s rules into the directory where Claude Code keeps its own.'
---

Uses: [Claude Code](https://code.claude.com/docs/en/overview), no method, `anb setup --rules native`.

[Claude Code](https://code.claude.com/docs/en/overview) loads the whole text of a team rule the moment the agent reads a file the rule covers, so the agent has the reason behind the rule as well as its title before it changes a line. `anb setup --rules native` makes this happen: it links the notebook's rules into `.claude/rules/`, where Claude Code looks for rules of its own. A rule your team writes in the notebook then loads the same way in every teammate's Claude Code. [Codex](https://github.com/openai/codex) and [Pi](https://github.com/earendil-works/pi), when they're set up in the same repository, get the rule's title with the file.

## Signing rule

The webhook service has one rule that an agent needs whole, reason included, before it touches the headers or the payload of a request:

<!-- fixture: webhook-delivery -->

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

## Set up

On a machine where Claude Code has run:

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

The link to the team's rules is committed with `.claude/`. The link to this clone's personal rules goes into `.git/info/exclude`, so git leaves it out, and the link in your home directory points to the rules of your global notebook, which [Personal and global notebooks](../documentation/personal-and-global-notebooks.md) describes.

## What Claude Code loads

Claude Code loads a rule with `paths` when the agent reads a file the paths match. It reads the rule from its real file under `.agent-notebook/rules/` and names it by that path. A rule that names no file loads when the session starts. agent-notebook's hook prints nothing for these rules, because Claude Code already has them. It still prints the decisions bound to a file the first time in a session the agent works with that file. [What a session receives](../documentation/what-a-session-receives.md#rules-as-a-list-as-files-or-off) compares rules as a list, as files and off.

## What your team shares

The link to the team's rules is committed, so every clone gets it, and a teammate's Claude Code loads the same rules with the same files. Another agent set up in the same repository, such as Codex or Pi, gets the rule's title from its hook the first time in a session it works with `src/deliver.ts` or `src/sign.ts`, with the rule's file to read for the body. An agent that only reads the block in [`AGENTS.md`](https://agents.md/) gets the same text when it runs `anb context` on the file:

<!-- output -->
```text
$ anb context src/deliver.ts
agent-notebook: 1 rule is bound to src/deliver.ts
  rule      rule.a-request-is-signed-over-the-exact-bytes-sent: A request is signed over the exact bytes sent
Read it before you change what it describes: .agent-notebook/rules/rule.a-request-is-signed-over-the-exact-bytes-sent.md
```

[What a session receives](../documentation/what-a-session-receives.md#how-each-agent-differs) lists, for each agent, what counts as working with a file.

## When we ran it

We ran this with Claude Code on a copy of the service, and again on a small repository of the two files alone, with a rule whose body named a header nobody could guess. In both, Claude Code loaded the rule the moment the agent read `src/deliver.ts`, from the rule file's own path. In the small repository the agent ran no `anb` command and still quoted the rule word for word. [Measurements](../sources/measurements.md#runs-on-a-webhook-service) has the runs.

[Setup](../documentation/setup.md#rules-loaded-by-claude-code) describes the links and how to take them out, and [A webhook service and its notebook](index.md) lists the other recipes.
