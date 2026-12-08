---
title: Other agents
description: 'A harness without an adapter: the notebook, anb context in one hook entry written by hand, and what each vendor page says, with the date it was read and whether the entry was run.'
---

This page is for a team whose harness has no adapter in anb. There is no setup beyond the notebook: a hook of any harness that can run a command and pass its output to the agent runs `anb context`, which prints the session-start text. `anb context <path>` and `anb context --prompt <text>` print the two other texts. The repository on this page is a small web shop whose instructions are in `AGENTS.md`.

<!-- fixture: agents-md -->

## Set up

<!-- output -->
```text
$ anb setup --agent none
       Found no agent and no CI; `--agent` and `--ci` name them
       Wrote .agent-notebook/config.toml
             min-version = "0.10.0"
       Wrote .agent-notebook/.gitignore
```

Setup writes the notebook and nothing outside it. `anb setup --agent agents-md` adds the block of [An agent that reads AGENTS.md](agents-md.md) to the instructions, so that an agent whose hook did not run still asks for the text.

## What a session sees

What the session receives is what `anb context` prints, in the field the harness reads. The notebook here holds the rule and the decision of the [Quickstart](../start/quickstart.md):

<!-- run: anb add rule "Prices are integers in cents" --body "A price or a total is a whole number of cents. A float loses a cent in the sum of a long cart." -->
<!-- run: anb add decision "Discounts apply to the cart total" --path 'src/cart.js#L1-L8' --body "The discount is computed on the subtotal and rounded once. Rounded on each line, it gains or loses a cent on a long cart." -->

<!-- output -->
```text
$ anb context
agent-notebook: no current task

Rules of this repository (1). Each is a file in .agent-notebook/rules/ that gives its reason.
  Prices are integers in cents
```

A harness that reads a JSON reply needs the text inside one field of an object. The entries below wrap it with `jq`, which reads the whole output as one string (`-Rs`).

## The harnesses

On 2026-12-04 the commands `cursor-agent`, `cursor`, `grok`, `copilot`, `opencode`, `gemini` and `agy` were looked up on the `PATH` of the machine this page was written on. None was found, and nothing was installed for this page. No entry on this page was run in its harness, so each is listed as not verified. Each entry follows the vendor page named beside it, read on 2026-12-04, and the output under it is what the command of the entry prints in this repository.

### A harness that reads `.cursor/hooks.json`

Not verified. The page `https://cursor.com/docs/agent/hooks` redirects to `https://docs.grok.com/build/agents-window/hooks`, which documents hooks for the project in `.cursor/hooks.json` and for the user in `~/.cursor/hooks.json`. Its `sessionStart` hook may return `additional_context`, which the page describes as "Additional context to add to the conversation's initial system context". Its `beforeSubmitPrompt` hook can allow or block a message and cannot add context to it. The page says that project hooks run without a separate trust step in one place, and that they require the workspace to be trusted in another.

```json
{
  "version": 1,
  "hooks": {
    "sessionStart": [
      { "command": "anb context | jq -Rs '{additional_context: .}'" }
    ]
  }
}
```

<!-- output -->
```text
$ anb context | jq -Rs '{additional_context: .}'
{
  "additional_context": "agent-notebook: no current task\n\nRules of this repository (1). Each is a file in .agent-notebook/rules/ that gives its reason.\n  Prices are integers in cents\n"
}
```

### GitHub Copilot CLI

Not verified. The page `https://docs.github.com/en/copilot/reference/hooks-reference` documents repository hooks in `.github/hooks/*.json`, a command hook with the fields `type`, `bash`, `powershell` and `command`, and a default timeout of 30 seconds. Of the `sessionStart` output it says: "Only `additionalContext` is consumed for `sessionStart` (command and HTTP variants)." Of the prompt it says: "Command and HTTP config-file `userPromptSubmitted` hooks have their output dropped", so a hook from a file cannot add text to a message.

```json
{
  "version": 1,
  "hooks": {
    "sessionStart": [
      { "type": "command", "bash": "anb context | jq -Rs '{additionalContext: .}'" }
    ]
  }
}
```

<!-- output -->
```text
$ anb context | jq -Rs '{additionalContext: .}'
{
  "additionalContext": "agent-notebook: no current task\n\nRules of this repository (1). Each is a file in .agent-notebook/rules/ that gives its reason.\n  Prices are integers in cents\n"
}
```

### Gemini CLI

Not verified. The page `https://geminicli.com/docs/hooks/reference/` says that Gemini CLI "was replaced by Antigravity CLI on June 18th, 2026". It documents hooks in the `hooks` object of `settings.json`, and names no place for that file. Its `SessionStart` hook may return `hookSpecificOutput.additionalContext`, and its `BeforeAgent` hook, which runs after the person sends a message, may add context to that turn.

```json
{
  "hooks": {
    "SessionStart": [
      { "hooks": [ { "type": "command", "command": "anb context | jq -Rs '{hookSpecificOutput: {additionalContext: .}}'" } ] }
    ]
  }
}
```

<!-- output -->
```text
$ anb context | jq -Rs '{hookSpecificOutput: {additionalContext: .}}'
{
  "hookSpecificOutput": {
    "additionalContext": "agent-notebook: no current task\n\nRules of this repository (1). Each is a file in .agent-notebook/rules/ that gives its reason.\n  Prices are integers in cents\n"
  }
}
```

### opencode

Not verified, and no entry was written. opencode has no hooks file: its pages `https://opencode.ai/docs/plugins/`, `https://opencode.ai/docs/build/plugins` and `https://opencode.ai/docs/build/plugins/server` describe plugins under `.opencode/plugins/`. The last of them documents a `context` hook that can add text to the system instructions before a request, and shows no complete plugin that uses it, so an entry would be a guess.

## What was measured

Nothing was run in these harnesses. The session-start text of this repository, in characters:

<!-- output -->
```text
$ anb context | wc -c | tr -d ' '
158
```

On a synthetic notebook of 4,330 records, `anb context` took 252 milliseconds at the median at a session start ([Measurements](../reference/measurements.md#how-long-the-check-and-the-context-take)).

## One setting at a time

`anb context` prints the same text whatever the `delivery` settings say, because the settings govern what `anb hook` prints. The settings that change the text itself apply:

| To get | Change |
|---|---|
| more of the task's log in the session-start text | `session-start.log-entries = 3` in `config.toml`, or in one machine's `local/config.toml` |
| a session start that does not run the check | `session-start.run-check = false`, in the same files |

## Undo

Delete the entry from the harness's file. Deleting `.agent-notebook/` removes the notebook.
