---
title: Give an agent every rule word for word
description: 'The signing rule of the webhook service is loaded whole by Claude Code when the agent reads src/deliver.ts, through the links that anb setup --rules native writes.'
---

Uses: Claude Code, no method, `anb setup --rules native`.

With `--rules native`, Claude Code receives the whole text of a rule when the agent reads a file the rule names. Claude Code loads rule files from `.claude/rules/` itself, and it loads a rule with `paths` when a matching file is read. Setup links the notebook's rules directory into `.claude/rules/`, so the signing rule of the webhook service loads together with `src/deliver.ts`, and anb's hook prints nothing for it.

## Rule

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

Its `paths` name the two files that sign and send a request. The body gives the reason, and the reason is what an agent needs before it touches the headers or the payload in those files.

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

Setup writes three links. The first points to the team's rules and is committed with `.claude/`. The second points to this clone's personal rules, and setup keeps it out of git. The third, in the home directory, points to the rules of the global notebook, which [Personal and global notebooks](../documentation/personal-and-global-notebooks.md) describes.

## What anb prints in Claude Code

Each command below gives `anb hook` an event in the shape Claude Code sends, cut down to the fields anb reads, and prints the reply that Claude Code reads:

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"SessionStart","source":"startup","session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"agent-notebook: no current task"}}
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Read","tool_input":{"file_path":"src/deliver.ts"},"session_id":"s1"}' | anb hook --agent claude-code; echo "exit $?"
exit 0
```

The session-start text lists only rules that name no path, so the signing rule is never in it. Claude Code runs the hook on the Read of `src/deliver.ts` too, and the hook prints nothing, because the rule's directory is linked and Claude Code loads the rule itself.

## What Claude Code did with it

Recorded with Claude Code 2.1.339 on 2026-12-08. In one set of runs, a repository was set up with `anb setup --rules native`, and its rule bound to `src/deliver.ts` and `src/sign.ts` had a title and a body the agent couldn't guess. The agent was asked to read `src/deliver.ts` and then to quote any rule about signing without opening a file:

- Claude Code reported the rule file as loaded right after the Read of `src/deliver.ts`. The reported reason was `path_glob_match`, and `src/deliver.ts` was named as the file that triggered the load. Nothing loaded the rule at session start.
- It named the rule by its real path under `.agent-notebook/rules/`, not by the link.
- Neither of anb's hooks printed anything for the rule, and no `anb` command ran in the session. The agent quoted the rule word for word.

In a run on this repository with the signing rule as shown above, the agent was asked to quote the line above each instruction file it had been given. It answered that the line was `Contents of`, followed by the real path of the rule file and a colon, and that the text under it was the rule's body without its front matter. That line is known only from the agent's answer, because Claude Code's output stream doesn't carry it.

## Every other agent in this repository

`delivery.rules = "native"` changes only what anb prints in Claude Code. Any other agent set up in the same repository gets the rule's title from its hook when it first touches `src/deliver.ts` or `src/sign.ts`, once per session. In Codex that is its first `apply_patch` of the file. The agent then opens the record for the body. `anb context` prints the same text that the hook brings:

<!-- output -->
```text
$ anb context src/deliver.ts
agent-notebook: 1 rule is bound to src/deliver.ts
  rule      rule.a-request-is-signed-over-the-exact-bytes-sent: A request is signed over the exact bytes sent
Read it before you change what it describes: .agent-notebook/rules/rule.a-request-is-signed-over-the-exact-bytes-sent.md
```

## What it costs a session

This was measured on the bench's shop, a different repository from the webhook service, on 2026-12-04 with Claude Code 2.1.336. The default setup and `--rules native` each had the record honoured in 32 of 32 sessions. The hooks added 950 characters to a session at the mean with rules as titles and 719 with rules as files. The second figure leaves out the rule files that Claude Code loads itself. Both setups are at the ceiling, so the data can't tell them apart in outcome ([Measurements](../sources/measurements.md#what-a-setup-changes-in-an-agents-work)).

[What a session receives](../documentation/what-a-session-receives.md) covers the three texts, when each one arrives and how each harness differs.
