---
title: Configuration
description: 'Every setting of a notebook with its default, the source of the default, its meaning and who changes it, and the environment variables anb reads.'
---

## The files

| File | Committed | Holds |
|---|---|---|
| `.agent-notebook/config.toml` | yes | the team's settings |
| a file named in `extends` | yes | the settings a skill or a methodology brings |
| `.agent-notebook/local/config.toml` | no | one machine's settings |

`anb setup` writes `format` and `min-version`. Every other setting has a default, and a file states a setting only where it departs from the default. `setup` and `migrate` follow the same rule when they write a setting: a key that returns to its default is removed.

A setting takes the value of the last file that sets it, in this order: the defaults, the extended files in the order `extends` lists them, `config.toml`, `local/config.toml`. A key or a value that a file may not hold is reported by `anb check` as `bad-config`, a warning, and the value before it stays in force.

The local file may set only what changes one person's sessions and replies: `delivery.session-start`, `delivery.first-touch`, `delivery.prompt`, `delivery.deadline-ms`, `session-start.log-entries`, `session-start.run-check`, `prompt.max-records`, `session.forget-after-days`, `messages.max-items` and `messages.max-nearest-names`. What `check` reports, what a record may contain and how rules are delivered are the team's settings, so every machine and CI agree on whether the notebook passes.

An extended file is a path in the repository, relative to its root. It may set any key except `format`, `extends` and `min-version`, so extended files do not chain. A missing file is `bad-config` and is skipped. Two extended files that declare the same field differently are `bad-config` too, and the later one applies.

## The settings

A file that states every default behaves as a file that states none:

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

A key names the part of anb where its effect shows, then what it sets. A number ends in its unit, such as `-ms`, `-days`, `-characters`, `-bytes` or the plural noun it counts, and its value is a bare integer; a ceiling says `max-`. A switch is a statement that holds when its value is `true`. `delivery.session-start` says whether a hook prints the session-start text, and the `session-start` settings say what that text holds.

The `delivery` settings say what a hook may print. They do nothing until `anb setup` installs a hook, and `anb context` prints the same texts whatever they say.

| Key | Default | Unit | Source of the default | Meaning | Who changes it, and why |
|---|---|---|---|---|---|
| `format` | `2` | a format number | the format this anb writes | the format the notebook is written in; anb refuses to write a notebook of a newer format | `anb migrate` |
| `min-version` | none: the notebook requires no version | a version | precedent, read on 2026-12-04: a missing `require-dbt-version` in dbt and a missing `min_version` in mise require nothing | the oldest anb that writes this notebook; an older anb reads it and refuses every command that writes it | `anb setup` and `anb migrate` write their own version when it is higher; a person who rolls out a version, or takes one back, edits the line |
| `extends` | `[]` | paths in the repository | none | settings files to read before this one | a team that adopts a methodology's skill, with `anb setup --extends` |
| `delivery.rules` | `"list"` | a word | the default setup is the fullest one; [Measurements](measurements.md#what-the-setup-changes-in-an-agents-work), 2026-12-04, found the variations with a notebook alike in outcome | how rules reach a session, the same for shared and personal rules. `"list"`: as title lines in anb's texts, the same in every harness. `"native"`: Claude Code loads the rule files through links, and anb's texts in Claude Code leave out what is linked. `"off"`: no rules in any text a hook prints | a Claude Code team that wants the whole text of each rule; a method whose own skill presents the rules |
| `delivery.session-start` | `true` | a switch | the same | the session-start hook prints its text | a person who wants the first-touch text and no opening text on their machine |
| `delivery.first-touch` | `true` | a switch | the same | the first-touch hook prints its text | a team that wants no process started on each tool call |
| `delivery.prompt` | `false` | a switch | [Measurements](measurements.md#how-often-a-line-of-the-prompt-text-is-useful), 2026-12-08: on messages people typed, a session opened the record of few lines | the prompt hook prints the records whose names and titles share words with a message; `anb setup` installs that hook only when it is on | a team or a person who wants lines beside a message |
| `delivery.deadline-ms` | `1000` | milliseconds | [Measurements](measurements.md#how-long-the-check-and-the-context-take), 2026-12-04: the slowest run of `anb hook`, 637 milliseconds, and of `anb context`, 815, rounded up to a whole second | how long `anb hook` works on one event before it prints nothing and exits 0 | a person on a slow machine or with a large notebook |
| `session-start.rules-max-characters` | `10000` | characters | [Measurements](measurements.md#how-many-characters-one-percent-of-a-context-window-holds), 2026-12-04: the smaller of one percent of the smallest default context window, counted in characters, and the 10,000 characters Claude Code documents for one hook text | the most characters the title lines of the rules without paths may take; `check` reports `rules-over-limit` above it | a team with many rules and a reason for a larger share of the context |
| `session-start.log-entries` | `1` | log entries | the last entry is where the previous session stopped; [Measurements](measurements.md#what-the-setup-changes-in-an-agents-work), 2026-12-04, found none, one and all entries alike in outcome | how many of the current task's last log entries the session-start text prints; `0` prints none | a method that resumes from more than the last entry, or keeps progress elsewhere |
| `session-start.run-check` | `true` | a switch | the default setup is the fullest one | the session-start text carries the number of errors `check` finds | a repository whose check is too slow for a session start and that has CI |
| `prompt.max-records` | `3` | records | chosen on a stand-in for real messages on 2026-12-03, the tasks of a private notebook each played as a message, and kept after the measurement on messages people typed on 2026-12-08 ([Measurements](measurements.md#how-often-a-line-of-the-prompt-text-is-useful)) | the most records the prompt text names for one message | a person who wants one line, or more |
| `session.forget-after-days` | `30` | days | precedent, read on 2026-12-08: Claude Code keeps session transcripts for 30 days by default so that a session can be resumed | the days after its last change that anb removes a session's file, and with it the session's current task and the records it received | a person who resumes sessions after a longer pause |
| `messages.max-items` | `3` | items | none: no source yet | how many places or commits a diagnostic lists before it counts the rest | a person who wants every place listed, or fewer |
| `messages.max-nearest-names` | `3` | names | none: no source yet | how many names nearest a missing one a refusal offers; `0` offers none | the same |
| `add.slug-max-bytes` | `64` | bytes | precedent: format 1 cut names at 64 bytes | the longest slug `add` makes from a title, cut at a word | a team that wants shorter or longer names |
| `start.record-branch` | `true` | a switch | the default setup is the fullest one | `start` records the checked-out branch in the task, and a session finds the task by its branch | people who work on the main branch, or who keep branch names out of records |
| `close.records` | `"keep"` | a word | none | what `close` does with the records that name the task: `"keep"` or `"archive"` | a method that archives a task's records with it |
| `close.require-outcome` | `true` | a switch | none | `close` refuses without `--outcome` | a method that writes outcomes in its tracker |
| `check.allow` | `[]` | warning codes | none | codes of warnings that are not reported | a team that links to paths outside the clone (`missing-link`) |
| `check.deny` | `[]` | warning codes | none | codes of warnings that are reported as errors | a team that wants a mention of a missing record to fail CI (`missing-mention`) |
| `fields.<name>.on` | none | record types | none | the types that may carry the declared field | a methodology; a notebook migrated from format 1 |
| `fields.<name>.values` | none | one-line strings | none | the values the declared field may take | the same |

A number below its least value is `bad-config`: `format`, `delivery.deadline-ms`, `session.forget-after-days`, `messages.max-items` and `add.slug-max-bytes` take 1 or more, every other number 0 or more.

`check.allow` and `check.deny` take the codes of the warnings: `missing-mention`, `missing-link`, `shared-branch`, `bad-config` and `version-too-old`. An error cannot be silenced. [Records and files](records.md#declared-fields) describes declared fields.

`min-version` is one full version as `anb --version` prints it, such as `"0.12.0"` or `"0.12.0-rc.1"`, compared by SemVer's precedence. Any other form is `bad-config`, and the notebook then requires no version. Only the team's file sets it: in the local file or in an extended file it is `bad-config` and ignored. `anb update` installs the version the notebook requires.

No setting of a team names a harness. Which agents receive the texts is recorded by what `anb setup` installed in their own files, and `anb setup --check` reads it from there.

The global notebook's `config.toml` holds one setting of the machine, `claude-config-dir`: Claude Code's configuration directory, where setup links the global notebook's rules. Absent, it is `~/.claude`. `anb setup --global --claude-config-dir <DIR>` writes it, from `~/` inside the home directory and absolute elsewhere, and removes it for `~/.claude`. It is an absolute path or one that starts with `~/`; in a project's file, a local file or an extended file it is `bad-config` and ignored.

## What no setting changes

- the grammar of a record file, the built-in fields, the names and the directory layout;
- the checksum of bound lines, the four statuses of a binding, and that `moved`, `modified` and `deleted` are errors that make `check` exit with 1;
- which records `check` reads: every record of the working set and of `local/`;
- what `anb context` prints for a given notebook;
- the texts the tool prints.

A record written under one team's settings is read the same way by any anb, and a notebook that passes `check` on one machine passes on every machine and in CI. No git call of `check` has a deadline, so the speed of a machine does not change its report.

## Environment

| Variable | Meaning |
|---|---|
| `ANB_AUTHOR` | the author of new records and log entries when git's `user.name` is not the right one, such as a shared build account |
| `ANB_AGENT` | the harness that writes a record or a log entry; `--agent` replaces it |
| `ANB_NOTEBOOK` | a notebook directory other than `.agent-notebook`; `--notebook` replaces it |
| `ANB_SESSION` | the session of a command run from an agent's shell, which the hooks of Claude Code and Pi export; an id that is not a plain file name is ignored |
| `CODEX_THREAD_ID` | the session of a command run inside Codex, which Codex sets in every shell command |
| `CLAUDE_CONFIG_DIR` | read only to be shown: when it names another directory than the configuration directory setup links into, the reply of `anb setup` says so; setup never links into it |
| `NO_COLOR` | no colour, also on a terminal |
