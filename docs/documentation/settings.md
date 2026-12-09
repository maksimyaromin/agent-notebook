---
title: Settings
description: 'Every setting of a notebook with its default and where the default comes from, which file may set it, what no setting changes, and the environment variables anb reads.'
---

Settings decide how agent-notebook behaves in your repository: whether a session gets rules as titles or as files, what the check reports, which fields a record may have. Every setting has a default, and a settings file states only what your team, or one person, changes. `anb setup` writes `format`, `min-version` and the keys its options name. A method brings its own settings, such as the fields its records use, in a file that `extends` names, so every clone reads the same settings.

## Three files

| File | Committed | Holds |
|---|---|---|
| `.agent-notebook/config.toml` | yes | the team's settings |
| a file named in `extends` | yes | the settings a method or a skill brings |
| `.agent-notebook/local/config.toml` | no | one machine's settings |

A setting takes its value from the last file that sets it, in this order: the defaults, the extended files in the order `extends` lists them, `config.toml`, `local/config.toml`. `anb check` reports a key or a value a file may not hold as the warning `bad-config`, and the value before it stays in force.

## What a person may set locally

`local/config.toml` may set only what changes one person's sessions and replies. Those keys are `delivery.session-start`, `delivery.first-touch`, `delivery.prompt`, `delivery.deadline-ms`, `session-start.log-entries`, `session-start.run-check`, `prompt.max-records`, `session.forget-after-days`, `messages.max-items` and `messages.max-nearest-names`. Everything else belongs to the team. That includes what `check` reports, what a record may contain and how a session gets rules, so every machine and every CI run judge the team's records alike:

<!-- fixture: webhook-delivery -->

<!-- output -->
```text
$ mkdir -p .agent-notebook/local
$ printf '[delivery]\nrules = "off"\nfirst-touch = false\n' > .agent-notebook/local/config.toml
$ anb check
warning[bad-config]: delivery.rules is set by the team and is ignored in local/config.toml
--> .agent-notebook/local/config.toml
 = help: set it in .agent-notebook/config.toml

     Summary 4 records, 3 bindings: 0 errors, 1 warning
```

`first-touch = false` applies on this machine, and `rules = "off"` is ignored.

## Extended files

An extended file is a path in the repository, relative to its root, that `anb setup --extends <file>` adds to `extends`. It may set any key except `format`, `extends` and `min-version`, so one extended file cannot pull in another. A missing file is `bad-config` and is skipped. Two extended files that declare the same field differently are `bad-config` too, and the later one applies. The team's settings are `config.toml` together with its extended files, and those are the settings `anb setup` reads when it decides which hook entries to write.

## Every setting

A file that states every default behaves like a file that states none:

```toml
format = 2
extends = []

[delivery]
rules = "list"
session-start = true
first-touch = true
prompt = false
deadline-ms = 1000

[session-start]
rules-max-characters = 10000
log-entries = 1
run-check = true

[prompt]
max-records = 3

[session]
forget-after-days = 30

[messages]
max-items = 3
max-nearest-names = 3

[add]
slug-max-bytes = 64

[start]
record-branch = true

[close]
records = "keep"
require-outcome = true

[check]
allow = []
deny = []
```

| Key | Default | Set in | What it changes | Where the default comes from |
|---|---|---|---|---|
| `format` | `2` | team | the record format of the notebook; `anb` refuses to write a notebook of a newer format; `anb migrate` changes it ([Versions](versions.md#notebooks-written-by-010)) | the format this `anb` writes |
| `min-version` | none | team | the oldest `anb` that writes this notebook; an older `anb` reads it and refuses every command that writes it ([Versions](versions.md#which-anb-may-write-a-notebook)) | a missing line requires no version |
| `extends` | `[]` | team | settings files read before this one | none |
| `delivery.rules` | `"list"` | team | how a session gets rules: `"list"` as titles in the hook's texts, `"native"` as files Claude Code loads through links, `"off"` in no text ([What a session receives](what-a-session-receives.md#rules-as-a-list-as-files-or-off)) | the default setup is the fullest one |
| `delivery.session-start` | `true` | team or local | whether a hook prints the session-start text | the same |
| `delivery.first-touch` | `true` | team or local | whether a hook prints the first-touch text | the same |
| `delivery.prompt` | `false` | team or local | whether a hook prints the records a message names; `anb setup` writes that hook only when the team's settings, `config.toml` or a file it extends, turn this on | few typed messages match a record ([Measurements](../sources/measurements.md#lines-beside-a-message)) |
| `delivery.deadline-ms` | `1000` | team or local | how long `anb hook` works on one event before it prints nothing and exits 0; reading the event and opening the notebook stay within 1,000 milliseconds whatever it says | a whole second, the unit Claude Code and Codex write hook timeouts in, and more than three times the slowest run of `anb hook` measured on a notebook of 4,330 records ([Measurements](../sources/measurements.md#how-long-a-check-a-context-and-a-hook-take)) |
| `session-start.rules-max-characters` | `10000` | team | the most characters the titles of the rules without paths may take; `check` reports `rules-over-limit` above it | the smaller of one percent of the smallest default context window, in characters, and the 10,000 characters Claude Code documents for one hook text ([Measurements](../sources/measurements.md#how-many-characters-one-percent-of-a-context-window-holds)) |
| `session-start.log-entries` | `1` | team or local | how many of the current task's last log entries the session-start text prints; `0` prints none | the last entry is where the previous session stopped; none, one and every entry were alike in outcome ([Measurements](../sources/measurements.md#what-a-setup-changes-in-an-agents-work)) |
| `session-start.run-check` | `true` | team or local | whether the session-start text includes the number of errors `check` finds | the default setup is the fullest one |
| `prompt.max-records` | `3` | team or local | the most records the text beside one message names | chosen on task titles standing in for messages, and left as it was by the replay on typed messages ([Measurements](../sources/measurements.md#lines-beside-a-message)) |
| `session.forget-after-days` | `30` | team or local | the days after its last change that a session's file is removed, and with it the session's current task and what it received | Claude Code keeps session transcripts for 30 days by default, so that a session can be resumed |
| `messages.max-items` | `3` | team or local | how many places or commits a diagnostic lists before it counts the rest | none |
| `messages.max-nearest-names` | `3` | team or local | how many names nearest a missing one a refusal offers; `0` offers none | none |
| `add.slug-max-bytes` | `64` | team | the longest name `add` makes from a title, cut at a word | format 1 cut names at 64 bytes |
| `start.record-branch` | `true` | team | `start` records the checked-out branch in the task, unless it is the default branch, and a session finds the task by its branch ([Tasks](tasks.md#which-task-is-current)) | the default setup is the fullest one |
| `close.records` | `"keep"` | team | what `close` does with the records that name the task: `"keep"` or `"archive"` ([Tasks](tasks.md#closing-a-task)) | none |
| `close.require-outcome` | `true` | team | `close` refuses without `--outcome` | none |
| `check.allow` | `[]` | team | warning codes that are not reported ([Check](check.md#errors-and-warnings)) | none |
| `check.deny` | `[]` | team | warning codes that are reported as errors | none |
| `fields.<name>.on` | none | team or extended file | the record types that may have the declared field ([Records](records.md#fields-a-team-declares)) | none |
| `fields.<name>.values` | none | team or extended file | the values the declared field may take | none |

`check.allow` and `check.deny` take the codes of the warnings: `missing-mention`, `missing-link`, `shared-branch`, `bad-config`, `version-too-old` and `git-failed-reading`. `min-version` is one full version as `anb --version` prints it, such as `"0.12.0"` or `"0.12.0-rc.1"`, compared by SemVer precedence. Any other form is `bad-config`, and the notebook then requires no version. `format`, `delivery.deadline-ms`, `session.forget-after-days`, `messages.max-items` and `add.slug-max-bytes` take 1 or more. Every other number takes 0 or more, and a number below its least value is `bad-config`.

## How a key is named

A key names the part of agent-notebook where its effect shows, then what it sets. A number ends in its unit, such as `-ms`, `-days`, `-characters` or `-bytes`, or in the plural noun it counts, and its value is a bare integer. A ceiling starts with `max-`. A switch is a statement that holds when its value is `true`. `delivery.session-start` says whether a hook prints the session-start text, and the `session-start` keys say what that text holds. The `delivery` keys do nothing until `anb setup` has installed a hook. An old name from an earlier release is not a setting: `check` reports it as `bad-config`, and nothing renames it.

## Claude Code's configuration directory

The global notebook's `config.toml` holds one setting of the machine, `claude-config-dir`. It names Claude Code's configuration directory, where setup links the global notebook's rules, and its default is `~/.claude`. `anb setup --global --claude-config-dir <DIR>` writes it, as a path from `~/` inside the home directory and as an absolute path elsewhere, and removes it for `~/.claude`. In a project's file, a local file or an extended file it is `bad-config` and ignored. [Personal and global notebooks](personal-and-global-notebooks.md#claude-code-rules-link) describes the link.

## What no setting changes

- the grammar of a record file, the built-in fields, the names and the directory layout;
- the checksum of bound lines, the statuses of a binding, and that `moved`, `modified` and `deleted` are errors that make `check` exit with 1;
- which records `check` reads: every record of the working set and of `local/`;
- the wording of the texts `anb` prints.

No setting of a notebook names an agent. Which agents receive the texts is recorded only by what `anb setup` installed in their own files, and `anb setup --check` reads it from there. A record written under one notebook's settings reads the same in any `anb`. The committed records and settings give `check` the same answer on every machine and in CI, since no git call of `check` has a deadline that a slow machine could miss. `check` also reads `local/`, which each clone holds for itself, so a personal record can fail the check in one clone and pass in every other.

## Environment variables

| Variable | What `anb` does with it |
|---|---|
| `ANB_AUTHOR` | takes it as the author of new records and log entries in place of git's `user.name`, for example under a shared build account |
| `ANB_AGENT` | records it as the agent that wrote a record or a log entry; `--agent` replaces it |
| `ANB_NOTEBOOK` | uses this notebook directory in place of `.agent-notebook`; `--notebook` replaces it |
| `ANB_SESSION` | takes it as the session of a command run from an agent's shell; the hooks of Claude Code and Pi export it, and an id that is not a plain file name is ignored |
| `CODEX_THREAD_ID` | takes it as the session of a command run inside Codex, which sets it in every shell command |
| `CLAUDE_CONFIG_DIR` | reads it only to show it: when it names a directory other than the one setup links into, the reply of `anb setup` says so; setup never links into it |
| `NO_COLOR` | prints no colour, on a terminal too |
