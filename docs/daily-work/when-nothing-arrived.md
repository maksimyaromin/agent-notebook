---
title: When nothing arrived
description: 'The agent changed a file and never mentioned the record bound to it. Find where the text stopped, checked in order from the repository to the session.'
---

The agent edited `src/retry.ts` and said nothing about the decision bound to it. Either agent-notebook had nothing to give at that moment, or something between the notebook and the model stopped the text. Look in this order: whether setup is in place for that agent, what the hook would have printed, whether the agent ran the hook, whether the session already had the record, whether a setting switched the moment off, and whether the hook ran out of time.

<!-- fixture: webhook-delivery -->

The repository here is the webhook delivery service from [Try it in one repository](../start/try-it-in-one-repository.md), set up for [Claude Code](https://code.claude.com/docs/en/overview) the default way, with two hook entries:

<!-- run: anb setup --agent claude-code --ci none && git add -A && git commit -qm "Set up agent-notebook" -->

## Is setup in place for this agent?

`anb setup --check` compares every part setup installs with what is in the repository and writes nothing. A clean run says `Unchanged` for each part and exits 0:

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

Here a merge has dropped the entry that runs before the agent's tools, so the agent's first work with a file never calls the hook:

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

`anb setup` writes the entry back. A part that is missing altogether shows as `Writing` and the command still exits 0, so read the lines as well as the exit status. An agent that is missing from the list was never set up: setup installs for the agents it finds in the repository, or for the ones `--agent` names in their place, and [Setup](../documentation/setup.md) says what it looks for.

Every entry runs `anb hook` by name, so it needs an `anb` on the `PATH` of the process the agent starts. On a machine where `anb --version` fails in that environment, the entry fails before the hook runs.

<!-- run: git restore .claude/settings.json -->

## What would `anb hook` have printed?

A hook gets one event on standard input and prints the reply the agent reads. You can give it the same event yourself. These are the fields Claude Code sends at a session start and before a read, cut to the ones the hook reads:

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"SessionStart","source":"startup","session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"agent-notebook: no current task"}}
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Read","tool_input":{"file_path":"src/retry.ts"},"session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"PreToolUse","additionalContext":"agent-notebook: 1 decision is bound to src/retry.ts\n  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410\nRead it before you change what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md"}}
```

If your replay prints the decision and the session never saw it, the text stopped in the agent or in the session, so go on to the next step. If it prints nothing, the hook had nothing to give at that moment. `anb hook` prints nothing and exits 0 when no notebook is found from the event's directory, when the moment is switched off, when the session already received every record that applies, and when its deadline passes. It never blocks the agent's tool or message. A hook entry with `--agent` that `anb hook` can't parse, such as one with an option this version doesn't know, prints the error and exits 1. `anb context src/retry.ts` prints what the file brings whatever the settings say, so it tells "nothing is bound" apart from "something held the text back".

A notebook still in format 1 gets one text at session start, which says that `anb migrate` rewrites it in format 2, and nothing at a read or an edit. [Versions](../documentation/versions.md) covers that text and the hook commands of earlier releases.

## Did Claude Code, Codex or Pi run a hook?

Each agent decides on its own whether a project's hook runs, and a hook it skips leaves your replay working and the session empty. Ask the questions that fit the agent:

- In [Codex](https://github.com/openai/codex): has a person reviewed this project's hooks in Codex?
- In [Pi](https://github.com/earendil-works/pi): is the project trusted?
- In Claude Code: did the session start at the root of the repository, or in a subdirectory?
- In any of them: did the agent work with the file in a way that counts? Reading, editing or writing it with the agent's file tools counts, and so does naming it in a shell command or giving it to a search tool as its path. A file the agent opens any other way, such as a file inside a directory the command names, or a path relative to a `cd` earlier in the same command, brings nothing until the agent runs `anb context <path>`. Neither does an edit through Claude Code's `NotebookEdit`.

[What a session receives](../documentation/what-a-session-receives.md) gives each agent's conditions and its tools.

## Did this session get that record already?

The hook gives a session each record once. Here the read brought the decision, so the edit that follows brings nothing:

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Edit","tool_input":{"file_path":"src/retry.ts"},"session_id":"s1"}' | anb hook --agent claude-code; echo "exit $?"
exit 0
```

It gives it again only after the session starts over. [What a session receives](../documentation/what-a-session-receives.md) lists the events that count in each agent, and a resumed session isn't one of them:

<!-- output -->
```text
$ printf '%s\n' '{"hook_event_name":"SessionStart","source":"resume","session_id":"s1"}' | anb hook --agent claude-code
{"hookSpecificOutput":{"hookEventName":"SessionStart","additionalContext":"agent-notebook: no current task"}}
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Read","tool_input":{"file_path":"src/retry.ts"},"session_id":"s1"}' | anb hook --agent claude-code; echo "exit $?"
exit 0
```

Search the transcript for `agent-notebook:` before you look further: the text may have arrived earlier in the session.

## Is a moment switched off?

`delivery.session-start`, `delivery.first-touch` and `delivery.prompt` decide what a hook may print. The text beside a message is off unless a team or a person turns it on. Any of them can be set in the team's `config.toml`, and also in one person's `.agent-notebook/local/config.toml`, which git never sees. A teammate who switched off the first touch on their machine gets nothing at a read:

<!-- output -->
```text
$ mkdir -p .agent-notebook/local && printf '[delivery]\nfirst-touch = false\n' > .agent-notebook/local/config.toml
$ printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Read","tool_input":{"file_path":"src/retry.ts"},"session_id":"s4"}' | anb hook --agent claude-code; echo "exit $?"
exit 0
$ anb context src/retry.ts
agent-notebook: 1 decision is bound to src/retry.ts
  decision  decision.every-failed-attempt-is-retried-except-a-410: Every failed attempt is retried except a 410
Read it before you change what it describes: .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
```

A rule follows `delivery.rules` as well. With `"off"` no rule is in any text a hook prints. With `"native"` Claude Code loads the rule files itself, and the hook leaves them out of its texts in Claude Code. [Settings](../documentation/settings.md) lists every key with its default.

## Did a hook run out of time?

`anb hook` gives up at `delivery.deadline-ms`, prints nothing and exits 0, so the session goes on without the text. When the replay above prints the text but only after a long wait, raise that setting for your machine in `.agent-notebook/local/config.toml`. A git that takes longer than the default deadline to answer while the hook opens the notebook has the same effect, whatever the setting says. Where git answers with an error instead, the texts still arrive, and the session-start text ends with git's error and asks the agent to tell you. [Settings](../documentation/settings.md) gives the default, and [Measurements](../sources/measurements.md#how-long-a-check-a-context-and-a-hook-take) how long the hook took on a large notebook.

[What a session receives](../documentation/what-a-session-receives.md) covers the texts, their moments and how each agent differs. [Setup](../documentation/setup.md) lists what setup installs for each agent and what `--check` compares. [Settings](../documentation/settings.md) gives the `delivery` keys and the deadline, and [Messages](../documentation/messages.md#setup-differs) the repair for `setup-differs`.
