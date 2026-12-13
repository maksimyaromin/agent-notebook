---
title: JSON output
description: 'What a program reads from anb with --json: the shape each command prints, the JSON and SARIF reports of anb check, the codes of replies and refusals, and what each exit code means.'
---

To work with the notebook from a script or another tool, use `--json`, which every command takes. [Let a script hand out work](../recipes/let-a-script-hand-out-work.md#start-a-task-in-each-turn) picks a task this way. With `--json`, standard output holds JSON, one value per line, and nothing meant for a person. `anb hook` and `anb skill` without a directory print the same with or without it: `anb hook` always prints what its agent reads, and `anb skill` prints `SKILL.md`.

The exit code says whether the command did its work, found an error, or refused. A reply, a refusal and a diagnostic each have a `code`. Read it first, because the code decides which fields follow. The records of `list` and `show` and the answers of `context` have shapes of their own and no `code`.

## What each command prints

<!-- fixture: webhook-delivery -->

<!-- output -->
```text
$ anb add task "Honour Retry-After on 429 and 503" --json
{"code":"added","record":"task.honour-retry-after-on-429-and-503","type":"task","file":".agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md","author":"Alice Baker","author_from":"git-user-name","task":null,"bindings":[],"archived":null,"empty_body":true}
$ anb start task.honour-retry-after-on-429-and-503 --json
{"code":"started","record":"task.honour-retry-after-on-429-and-503","file":".agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md","assignee":"Alice Baker","branch":null,"branch_written":false,"next_step":null}
$ anb list tasks --json
{"name":"task.honour-retry-after-on-429-and-503","type":"task","place":"shared","file":".agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md","title":"Honour Retry-After on 429 and 503","author":"Alice Baker","agent":null,"created":"2026-12-01","tags":[],"task":null,"supersedes":null,"assignee":"Alice Baker","branch":null,"paths":[],"links":[],"fields":{}}
{"name":"task.let-a-customer-replay-failed-deliveries-from-the-dashboard","type":"task","place":"shared","file":".agent-notebook/tasks/task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md","title":"Let a customer replay failed deliveries from the dashboard","author":"Imke Thornapple","agent":null,"created":"2026-12-01","tags":[],"task":null,"supersedes":null,"assignee":null,"branch":null,"paths":[],"links":[],"fields":{}}
$ anb context --json
{"task":{"current":"one","name":"task.honour-retry-after-on-429-and-503","title":"Honour Retry-After on 429 and 503","file":".agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md","assignee":null,"next_step":null,"log":[]},"rules":[],"local":[],"global":[],"older_format":[],"errors":0}
$ anb context src/retry.ts --json
[{"path":"src/retry.ts","records":[{"name":"decision.every-failed-attempt-is-retried-except-a-410","title":"Every failed attempt is retried except a 410","type":"decision","file":".agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md","status":"unchanged"}],"notes":0}]
$ anb close --json; echo "exit code $?"
{"code":"no-outcome","level":"error"}
exit code 2
```

A command that writes prints one object for each thing it did, and `code` names the reply: `added`, `bound`, `removed`, `started`, `logged`, `closed`, `archived`, `restored`, `moved`, `set-up`, `migrated`, `wrote`, `installed` or `unchanged`. `anb archive` with two names prints two `archived` objects. A refusal is one object on standard output with the code of the refusal, the fields of its message and `"level":"error"`, like `no-outcome` above. The codes are the ones [Messages](messages.md) lists, and the fields hold the facts that the text prints.

In `context`, `assignee` names the person a task is assigned to only when that's someone other than the person asking, meaning the author `anb` would write for a new record. Alice started the task above, so in her own context it's `null`.

| Command | Standard output with `--json` |
|---|---|
| `add`, `bind`, `start`, `log`, `close`, `archive`, `restore`, `move`, `setup`, `migrate`, `update`, `skill <directory>` | one object per reply |
| `list` | one object per record with its typed fields, and no count line |
| `show` | one object: the record's place and file, each binding with its status, the records it links to, the records that supersede or name it, and its text |
| `context` | at session start, one object: the current task, the rules from the notebook, from `local/` and from the global notebook, `older_format`, a list of the notebooks of format 1 it met (an empty list otherwise), and the count of errors; with paths, one array with an item for each path; with `--prompt`, one array of records |
| `check` | one object per diagnostic, then one `summary` object |
| `setup --check` | the `set-up` object, then one `setup-differs` object for each installed part that differs |
| `skill <directory> --check` | one `skill-differs` object for each file that differs |
| `hook` | the reply its agent reads, with or without `--json` |
| `skill` without a directory | `SKILL.md` as text, with or without `--json` |

`--json` also means that nobody is asked anything. `anb setup --json` with no options plans the setup that `--yes` would and opens no wizard. `anb update --json` installs only with `--yes` ([Versions](versions.md#when-anb-update-asks-first)). A command that only reads prints no warning about the notebook's `min-version`.

When git fails in the repository, `context` and `show` still answer on standard output, and they print the `git-failed-reading` warning as one JSON object on standard error.

Arguments that `anb` can't parse are the exception to the shape: the parser prints its usage text to standard error, not JSON, and exits with 2, or with 1 for `anb hook`. The hook command of an earlier release isn't parsed this way; the exit codes below say what it gets.

## Check as JSON and SARIF

`anb check --json` is the same as `anb check --output-format json`. Here Imke has committed a change to the lines a decision is bound to:

<!-- run: git apply "$STEPS/retry-after.patch" && git -c user.name="Imke Thornapple" -c user.email=imke@example.com commit -qam "Honour Retry-After on 429 and 503 responses" -->

<!-- output -->
```text
$ anb check --json; echo "exit code $?"
{"code":"modified","record":"decision.every-failed-attempt-is-retried-except-a-410","type":"decision","file":".agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md","line":7,"column":15,"length":18,"path":"src/retry.ts","renamed":null,"changes":{"since":"45b79c1","commits":[{"id":"c1032da","author":"Imke Thornapple","date":"2026-12-01","subject":"Honour Retry-After on 429 and 503 responses"}],"count":1},"level":"error"}
{"code":"summary","records":5,"bindings":3,"errors":1,"warnings":0,"fixable":0}
exit code 1
$ anb check --output-format sarif
{
  "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
  "version": "2.1.0",
  "runs": [
    {
      "tool": {
        "driver": {
          "name": "anb",
          "version": "0.30.1",
          "rules": [
            {
              "id": "modified"
            }
          ]
        }
      },
      "results": [
        {
          "ruleId": "modified",
          "level": "error",
          "message": {
            "text": "the bound lines have changed"
          },
          "locations": [
            {
              "physicalLocation": {
                "artifactLocation": {
                  "uri": ".agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md"
                },
                "region": {
                  "startLine": 7,
                  "startColumn": 15,
                  "endColumn": 33
                }
              }
            }
          ]
        }
      ]
    }
  ]
}
```

Each JSON diagnostic gives its place in the record (`file`, `line`, `column`, `length`) and the facts of its message. A failing binding also lists the commits that changed the bound file, when git could name them. `level` is the level your settings give the code, so a warning listed in `check.deny` arrives as `"level":"error"`. The `summary` object comes last and counts what the text report counts.

`--output-format sarif` prints one SARIF 2.1.0 document over several lines, with no summary. Its `rules` list every code that occurs, each once. Each result has the code as `ruleId`, the level, the message without its notes and help line, and the place in the record. That place is `startLine`, `startColumn` and `endColumn` for a diagnostic that points at a span, `startLine` alone for one that names only a line, and no location for one that names no file. The commits and the other facts of the JSON objects aren't in the SARIF document.

With `--output-file <file>`, the chosen format goes to that file and standard output gets the text report, for the person who reads the job's log. [Check](check.md#output-formats) describes the GitHub and GitLab formats.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | the command did what it was asked; `check` found no error, whatever its warnings |
| 1 | `check` found an error, or `skill --check` or `setup --check` found a file that differs; also `anb hook` with arguments it cannot parse, and the hook command of an earlier release where the project notebook is not format 1 |
| 2 | a refusal, or arguments any other command could not parse; also `anb update` or the setup wizard ended because the person declined or cancelled |

`anb hook` exits with 0 once its arguments parse, even when it prints nothing or gives up at `delivery.deadline-ms`. With arguments it can't parse, such as `--agent` next to an option this `anb` doesn't have, it exits with 1, which doesn't block the session, and prints the parser's error and one line of its own to standard error.

The hook command of an earlier release, `anb hook` without `--agent` or `anb status --hook`, gets the format 1 session-start text and exits with 0 while the project notebook is format 1. Otherwise it prints nothing on standard output and exits with 1, with a line on standard error that names `anb setup` ([Versions](versions.md#notebooks-written-by-010)).

## Who wrote a record

A record and a log entry name a person and, where one is known, an agent. `anb add` reports in `author_from` where the author came from: `git-user-name` for git's `user.name`, or `anb-author` when `ANB_AUTHOR` was set. `--agent` on `add`, or else `ANB_AGENT`, fills the `agent` field of a new record, and `ANB_AGENT` fills it on a log entry. `ANB_SESSION` names the session a command belongs to, and `start` then makes the task current for that session as well as for the working tree ([Tasks](tasks.md#which-task-is-current)).

A script that works on someone's behalf sets these variables in its own environment. [Settings](settings.md#environment-variables) lists every variable `anb` reads.
