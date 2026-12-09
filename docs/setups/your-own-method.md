---
title: Your own method
description: 'A method''s skill that ships its settings for the notebook, its declared fields and defaults; and for a scheme nobody described, the files, the check, the three forms of context and --json.'
---

This page is for two kinds of work. A team that works by a method of its own, with a skill that says how work is planned, picked and closed, gives the method the notebook as its store: typed records under version control, fields of the method's own and a check. Someone with a harness, an orchestrator, a scheduler or a script of their own uses the notebook through its files and its commands, with no setup beyond the notebook itself. The repository on this page is a small web shop whose team works by a skill called `our-method`.

<!-- fixture: our-method -->

## A skill that ships its settings

A method that needs fields or other defaults ships a settings file beside its `SKILL.md`:

```text
.claude/skills/our-method/
├── SKILL.md        the method: when to write a task, what a priority means, how work is closed
└── anb.toml        the settings the method needs
```

<!-- output -->
```text
$ cat .claude/skills/our-method/anb.toml
[fields.priority]
on = ["task"]
values = ["p0", "p1", "p2", "p3"]

[fields.review-by]
on = ["rule", "decision"]

[close]
records = "archive"

[session-start]
log-entries = 3
```

This one declares a priority for tasks and a date to review rules and decisions by, archives the records of a task when the task is closed, and prints the last three entries of the current task's log when a session starts. The team adopts it with one command, which adds one line to its own settings:

<!-- output -->
```text
$ anb setup --extends .claude/skills/our-method/anb.toml
       Found .claude/
       Wrote .agent-notebook/config.toml
             min-version = "0.10.0"
             extends = [".claude/skills/our-method/anb.toml"]
             2 fields declared by it: priority, review-by
       Wrote .agent-notebook/.gitignore
       Wrote .claude/settings.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .claude/skills/anb/
       Wrote CLAUDE.md
             the agent-notebook block
$ cat .agent-notebook/config.toml
format = 2
min-version = "0.10.0"
extends = [".claude/skills/our-method/anb.toml"]
$ git add --all
$ git commit --quiet --message "Set up agent-notebook"
```

An extended file may set every key but `format`, `extends` and `min-version`, so extended files do not chain. Its path is inside the repository. When the skill is updated, its fields are updated with it, and nobody copies a table into `config.toml`.

## The method's fields

The tool stores, validates, prints and selects by a declared field, and gives it no meaning: what a priority means is the method's. The method's skill writes its fields with the tool's commands:

<!-- output -->
```text
$ anb add task "Show the shipping fee on the receipt" --field priority=p1
       Added task.show-the-shipping-fee-on-the-receipt
             .agent-notebook/tasks/task.show-the-shipping-fee-on-the-receipt.md
             author: Alice Baker (git user.name)
$ anb add task "Accept gift cards" --field priority=urgent
error[bad-value]: priority cannot be "urgent"
--> .agent-notebook/tasks/task.accept-gift-cards.md:5:11
 = note: expected one of p0, p1, p2 and 1 more
 = help: use one of these values, or add this one to the values of [fields.priority] in .agent-notebook/config.toml
$ anb add task "Accept gift cards" --field priority=p2
       Added task.accept-gift-cards
             .agent-notebook/tasks/task.accept-gift-cards.md
             author: Alice Baker (git user.name)
$ anb list tasks --field priority=p1
task.show-the-shipping-fee-on-the-receipt  Show the shipping fee on the receipt
1 task
```

A field written by hand is checked as well. Here the name is mistyped in the file:

<!-- run: sed 's/^priority:/priorty:/' .agent-notebook/tasks/task.accept-gift-cards.md > task.md && mv task.md .agent-notebook/tasks/task.accept-gift-cards.md -->

<!-- output -->
```text
$ anb check
error[unknown-field]: `priorty` is not a field
 --> .agent-notebook/tasks/task.accept-gift-cards.md:5:1
  |
5 | priorty: p2
  | ^^^^^^^ neither built in nor declared in config.toml
  |
  = help: a declared field has a similar name: `priority`

     Summary 2 records, 0 bindings: 1 error, 0 warnings
```

<!-- run: sed 's/^priorty:/priority:/' .agent-notebook/tasks/task.accept-gift-cards.md > task.md && mv task.md .agent-notebook/tasks/task.accept-gift-cards.md -->

[Records and files](../reference/records.md#declared-fields) describes declared fields.

## A session on a task

The method's `session-start.log-entries = 3` changes what a session starts with: the current task comes with up to three of the last entries of its log, where the default is one.

<!-- output -->
```text
$ anb start receipt
     Started task.show-the-shipping-fee-on-the-receipt
             .agent-notebook/tasks/task.show-the-shipping-fee-on-the-receipt.md
             assignee: Alice Baker
$ anb add decision "The receipt prints the fee on its own line" --path 'src/cart.js#L1-L8' --field review-by=2027-06-01
       Added decision.the-receipt-prints-the-fee-on-its-own-line
             .agent-notebook/decisions/decision.the-receipt-prints-the-fee-on-its-own-line.md
             author: Alice Baker (git user.name)
             task: task.show-the-shipping-fee-on-the-receipt
       Bound src/cart.js#L1-L8
             checksum: 08899d16d90d992e
$ anb log "The fee line is under the total."
      Logged task.show-the-shipping-fee-on-the-receipt
             2026-12-01 Alice Baker: The fee line is under the total.
$ anb log "The total line reads Total with shipping."
      Logged task.show-the-shipping-fee-on-the-receipt
             2026-12-01 Alice Baker: The total line reads Total with shipping.
$ anb context
agent-notebook: the current task is task.show-the-shipping-fee-on-the-receipt
  Title: Show the shipping fee on the receipt
  Log entry (2026-12-01, Alice Baker): The fee line is under the total.
  Last log entry (2026-12-01, Alice Baker): The total line reads Total with shipping.
  File: .agent-notebook/tasks/task.show-the-shipping-fee-on-the-receipt.md
```

## What was measured

Each log entry the setting adds is text in the session's context. The text a session starts with was counted on this repository in characters: first with the method's `log-entries = 3`, which prints both entries of the task's log, then with the default of one, set for this machine in `local/config.toml`:

<!-- output -->
```text
$ anb context | wc -c | tr -d ' '
357
```

<!-- run: printf '[session-start]\nlog-entries = 1\n' > .agent-notebook/local/config.toml -->

<!-- output -->
```text
$ anb context | wc -c | tr -d ' '
285
```

<!-- run: rm .agent-notebook/local/config.toml -->

## A scheme nobody described

There is no setup for a harness without an adapter, an orchestrator or a script. Four things compose, and each works the same whatever was installed:

- the files: Markdown with a short header, one record each, in a layout that [Records and files](../reference/records.md) describes;
- `anb check`, with an exit code and `--json`;
- `anb context` in its three forms, as text or with `--json`;
- every other command, with `--json`.

`anb check` exits with 0 when the notebook passes and with 1 when it has an error. With `--json` it prints one object for each diagnostic and one for the summary:

<!-- run: sed 's/^priority:/priorty:/' .agent-notebook/tasks/task.accept-gift-cards.md > task.md && mv task.md .agent-notebook/tasks/task.accept-gift-cards.md -->

<!-- output -->
```text
$ anb check --json; echo "exit $?"
{"code":"unknown-field","record":"task.accept-gift-cards","file":".agent-notebook/tasks/task.accept-gift-cards.md","line":5,"column":1,"length":7,"field":"priorty","near":"priority","settings":".agent-notebook/config.toml","level":"error"}
{"code":"summary","records":3,"bindings":1,"errors":1,"warnings":0,"fixable":0}
exit 1
```

<!-- run: sed 's/^priorty:/priority:/' .agent-notebook/tasks/task.accept-gift-cards.md > task.md && mv task.md .agent-notebook/tasks/task.accept-gift-cards.md -->

`anb context` prints what a session starts with, what a file brings to it and what a message brings to it:

<!-- output -->
```text
$ anb context
agent-notebook: the current task is task.show-the-shipping-fee-on-the-receipt
  Title: Show the shipping fee on the receipt
  Log entry (2026-12-01, Alice Baker): The fee line is under the total.
  Last log entry (2026-12-01, Alice Baker): The total line reads Total with shipping.
  File: .agent-notebook/tasks/task.show-the-shipping-fee-on-the-receipt.md
$ anb context src/cart.js
agent-notebook: 1 decision is bound to src/cart.js
  decision  decision.the-receipt-prints-the-fee-on-its-own-line: The receipt prints the fee on its own line
Read it before you change what it describes: .agent-notebook/decisions/decision.the-receipt-prints-the-fee-on-its-own-line.md
$ anb context --prompt "where does the receipt show the shipping fee"
agent-notebook: 1 record matches this message
  decision.the-receipt-prints-the-fee-on-its-own-line: The receipt prints the fee on its own line
`anb show <name>` prints a record.
$ anb context --json
{"task":{"current":"one","name":"task.show-the-shipping-fee-on-the-receipt","title":"Show the shipping fee on the receipt","file":".agent-notebook/tasks/task.show-the-shipping-fee-on-the-receipt.md","assignee":null,"next_step":null,"log":[{"date":"2026-12-01","author":"Alice Baker","agent":null,"text":"The fee line is under the total."},{"date":"2026-12-01","author":"Alice Baker","agent":null,"text":"The total line reads Total with shipping."}]},"rules":[],"local":[],"global":[],"older_format":[],"errors":0}
```

A hook of any harness that can run a command and pass its output to the agent is one line, `anb context`; the two other forms take the path the agent is about to change and the message the person sent. `anb list` and `anb show` read the records:

<!-- output -->
```text
$ anb list --json
{"name":"decision.the-receipt-prints-the-fee-on-its-own-line","type":"decision","place":"shared","file":".agent-notebook/decisions/decision.the-receipt-prints-the-fee-on-its-own-line.md","title":"The receipt prints the fee on its own line","author":"Alice Baker","agent":null,"created":"2026-12-01","tags":[],"task":"task.show-the-shipping-fee-on-the-receipt","supersedes":null,"assignee":null,"branch":null,"paths":["src/cart.js#L1-L8"],"links":[],"fields":{"review-by":"2027-06-01"}}
{"name":"task.accept-gift-cards","type":"task","place":"shared","file":".agent-notebook/tasks/task.accept-gift-cards.md","title":"Accept gift cards","author":"Alice Baker","agent":null,"created":"2026-12-01","tags":[],"task":null,"supersedes":null,"assignee":null,"branch":null,"paths":[],"links":[],"fields":{"priority":"p2"}}
{"name":"task.show-the-shipping-fee-on-the-receipt","type":"task","place":"shared","file":".agent-notebook/tasks/task.show-the-shipping-fee-on-the-receipt.md","title":"Show the shipping fee on the receipt","author":"Alice Baker","agent":null,"created":"2026-12-01","tags":[],"task":null,"supersedes":null,"assignee":"Alice Baker","branch":null,"paths":[],"links":[],"fields":{"priority":"p1"}}
```

## Closing a task

The method's `close.records = "archive"` changes what `close` does: the records that name the task move to the archive with it.

<!-- output -->
```text
$ anb close --outcome "Done: the receipt shows the shipping fee on a line of its own."
      Closed task.show-the-shipping-fee-on-the-receipt
             .agent-notebook/archive/tasks/task.show-the-shipping-fee-on-the-receipt.md
    Archived decision.the-receipt-prints-the-fee-on-its-own-line
```

## Undo

`anb setup --remove` takes out the hooks, the reference skill and the block that setup wrote, and leaves `extends` and the records. Deleting the line from `config.toml` leaves the method's fields undeclared, and `anb check` then reports each as `unknown-field`.
