---
title: When nothing arrived
description: 'The agent changed a file and never mentioned the record bound to it. How to find where the text stopped, working from the repository towards the session.'
---

The agent edited `src/retry.ts` and never mentioned the decision bound to it. Either agent-notebook had nothing to give at that moment, or something between the notebook and the model stopped the text. Find where it stopped by checking in order, from the repository to the session: is setup in place, what would the hook have printed, did the agent run it, had the session already received the record, is a setting holding it back, did the hook run out of time.

<!-- fixture: webhook-delivery -->

The repository is the webhook delivery service from the [Quickstart](../start/quickstart.md), set up for Claude Code with the defaults.

<!-- run: anb setup --agent claude-code --ci none && git add -A && git commit -qm "Set up agent-notebook" -->

## Is setup in place for this agent?

`anb setup --check` compares everything setup installs with what's in the repository, and writes nothing. When all is well, every part says `Unchanged` and the command exits 0:

<!-- output -->
```text
$ anb setup --check; echo "exit $?"
       Found .claude/
   Unchanged .agent-notebook/config.toml
   Unchanged .agent-notebook/.gitignore
   Unchanged .claude/settings.json
   Unchanged .claude/skills/anb/
   Unchanged CLAUDE.md
warning: --check: nothing was written
exit 0
```

Here a merge has dropped the hook entry that runs before the agent's tools, so the agent's first work with a file never calls the hook:

<!-- run: jq 'del(.hooks.PreToolUse)' .claude/settings.json > settings.json && mv settings.json .claude/settings.json -->
<!-- output -->
```text
$ anb setup --check; echo "exit $?"
       Found .claude/
   Unchanged .agent-notebook/config.toml
   Unchanged .agent-notebook/.gitignore
     Writing .claude/settings.json
             2 hook entries: SessionStart, PreToolUse
   Unchanged .claude/skills/anb/
   Unchanged CLAUDE.md
warning: --check: nothing was written
error[setup-differs]: .claude/settings.json differs from what anb setup writes
 |
 = help: run `anb setup`
exit 1
```

Running `anb setup` puts the entry back. Read the lines as well as the exit status: a part that's missing altogether also shows as `Writing`, and then the command still exits 0. An agent that isn't in the list at all was never set up. Setup installs for the agents it finds in the repository, or for the ones you name with `--agent`, and [Setup](../documentation/setup.md#what-setup-looks-for) says what it looks for.

Every hook entry runs `anb hook` by name, so `anb` has to be on the `PATH` of the process the agent starts. If `anb --version` fails in that environment, the entry fails before the hook gets to run.

<!-- run: git restore .claude/settings.json -->

## What would `anb hook` have printed?

A hook receives one event on standard input and prints the reply the agent reads, so you can give it the same event yourself. These are the fields Claude Code sends at session start and before a read, cut to the ones the hook reads:

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"SessionStart","source":"startup","session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"agent-notebook: no current task"}}
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Read","tool_input":{"file_path":"src/retry.ts"},"session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"agent-notebook: 1 decision is bound to src/retry.ts\n  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410\nRead it before you change or explain what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md"}}
```

If your replay prints the decision and the session never saw it, the text was lost in the agent or in the session, and the next section applies. If it prints nothing, the hook had nothing to give at that moment. `anb hook` prints nothing and exits 0 when it finds no notebook from the event's directory, when that moment is switched off, when the session has already received every record that applies, and when its deadline passes. It never blocks the agent's tool call or message. A hook entry with `--agent` that `anb hook` can't parse, such as one with an option this version doesn't know, prints the error and exits 1.

To tell "nothing is bound" from "something held the text back", run `anb context src/retry.ts`. It prints what the file brings whatever the settings say.

A notebook that's still in format 1 gives its sessions one text at session start, which says that `anb migrate` rewrites the notebook in format 2, and nothing at a read or an edit. [Versions](../documentation/versions.md#notebooks-written-by-010) covers that text and the hook commands of earlier releases.

## Did your agent run its hook?

Each agent decides for itself whether to run a project's hooks. When it skips one, your replay works and the session still gets nothing:

- Codex: has someone reviewed this project's hooks in Codex?
- Pi: is the project trusted?
- Claude Code: did the session start at the root of the repository, or in a subdirectory?
- Any agent: did it work with the file in a way that counts? Reading, editing or writing the file with the agent's file tools counts, and so does naming it in a shell command or giving it to a search tool as the path. Other routes don't: a file inside a directory the command names, a path relative to a `cd` earlier in the same command, or an edit through Claude Code's `NotebookEdit`. Those bring nothing until the agent runs `anb context <path>`.

[What a session receives](../documentation/what-a-session-receives.md#how-each-agent-differs) gives each agent's conditions and its tools.

## Did this session get that record already?

The hook gives a session each record once. In the replay above the read brought the decision, so the edit that follows brings nothing:

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{"file_path":"src/retry.ts"},"session_id":"s1"}' | anb hook --agent claude-code; echo "exit $?"
exit 0
```

The record comes again only after the session starts over. [What a session receives](../documentation/what-a-session-receives.md#once-per-session) lists the events that count as starting over in each agent, and resuming a session isn't one of them:

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"SessionStart","source":"resume","session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"agent-notebook: no current task"}}
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Read","tool_input":{"file_path":"src/retry.ts"},"session_id":"s1"}' | anb hook --agent claude-code; echo "exit $?"
exit 0
```

Search the transcript for `agent-notebook:` before you look further. The text may have arrived earlier in the session.

## Is a moment switched off?

The settings `delivery.session-start`, `delivery.first-touch` and `delivery.prompt` decide what a hook may print. The last one, the text beside a message, is off unless someone turns it on. Each can be set in the shared `config.toml` and also in your own `.agent-notebook/local/config.toml`, which git never sees, so look in both. With the first touch switched off in `local/config.toml`, a read brings nothing:

<!-- output -->
```text
$ mkdir -p .agent-notebook/local && printf '[delivery]\nfirst-touch = false\n' > .agent-notebook/local/config.toml
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Read","tool_input":{"file_path":"src/retry.ts"},"session_id":"s4"}' | anb hook --agent claude-code; echo "exit $?"
exit 0
$ anb context src/retry.ts
agent-notebook: 1 decision is bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
Read it before you change or explain what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
```

Rules also depend on `delivery.rules`. With `"off"`, no text a hook prints includes a rule. With `"native"`, Claude Code loads the rule files itself, and the hook leaves them out of its own texts there. [Settings](../documentation/settings.md#every-setting) lists every key with its default.

## Did a hook run out of time?

`anb hook` gives up after `delivery.deadline-ms`: it prints nothing, exits 0, and the session goes on without the text. If your replay prints the text but only after a long wait, raise the setting for your machine in `.agent-notebook/local/config.toml`. A slow git has the same effect. When git takes longer than the default deadline to answer while the hook is opening the notebook, the hook gives up whatever the setting says. When git answers with an error instead, the texts still arrive, and the session-start text ends with git's error and asks the agent to tell you. [Settings](../documentation/settings.md#every-setting) gives the default, and [Measurements](../sources/measurements.md#how-long-a-check-a-context-and-a-hook-take) shows how long the hook took on a large notebook.

[What a session receives](../documentation/what-a-session-receives.md) covers the texts, their moments and how each agent differs. [Setup](../documentation/setup.md) lists what setup installs for each agent and what `--check` compares. [Settings](../documentation/settings.md) has the `delivery` keys and the deadline, and [Messages](../documentation/messages.md#setup-differs) the repair for `setup-differs`.
