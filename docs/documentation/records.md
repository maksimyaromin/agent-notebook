---
title: Records
description: 'What a record file holds: its type, its fields, the fields you declare yourself, its name, what it refers to, and how it ends.'
---

A notebook is made of records, and everything a session gets from it comes out of them. A record is one Markdown file under `.agent-notebook/`: a short YAML frontmatter, then a body in plain Markdown. People and agents both write records, by hand in an editor or with `anb add`, which fills in the name, the author and the date. However a record was written, `anb check` reads it and points at the line that breaks a rule.

## What a notebook directory holds

This is the notebook of the webhook delivery service that the examples in this documentation use:

```text
.agent-notebook/
├── config.toml        settings of the team
├── .gitignore         one line: local/
├── tasks/
│   └── task.let-a-customer-replay-failed-deliveries-from-the-dashboard.md
├── rules/
│   └── rule.a-request-is-signed-over-the-exact-bytes-sent.md
├── decisions/
│   └── decision.every-failed-attempt-is-retried-except-a-410.md
├── notes/
│   └── note.delivery-and-attempt.md
└── local/             once a command creates it
    └── .gitignore     one line: *
```

The directory a record sits in is its type, and the file name is the record's name plus `.md`. As you use the notebook, `archive/` and `local/` appear next to these. `archive/` holds records that have ended, in the same directories under the same names. `local/` holds what belongs to this clone only. git ignores it twice over: through the line in the outer `.gitignore`, and through `local/.gitignore`, which `anb` writes whenever one of its commands creates the directory. [Personal and global notebooks](personal-and-global-notebooks.md#local-in-one-clone) describes it.

## Record types

Each type exists because agent-notebook does something for it that it does for no other type. The table uses the term first touch: the first time in a session the agent works with a file, by reading or changing it, pointing a search tool at it, or naming it in a shell command.

| Type | What agent-notebook does for this type only |
|---|---|
| `task` | It can be the current task of a session or a working tree, it keeps a log, and it ends with `anb close` and an outcome. [Tasks](tasks.md) follows one from start to close. |
| `rule` | A session gets it without asking, and `delivery.rules` decides how. With `"list"`, a rule that names no path is listed by title when a session starts, and a rule with paths when the session first touches a file it names. With `"native"`, Claude Code loads the rule's file itself, as one of its own rule files. With `"off"`, no rule is listed ([Settings](settings.md#every-setting)). |
| `decision` | It is listed when a session first touches a file it's bound to, and it can be bound to lines of code with a checksum. |
| `note` | It is never listed at first touch; the first-touch text only counts it. A session finds it with `anb list` and `anb show`, or through the match on a person's message where `delivery.prompt` is on. |

On a rule, `paths` are patterns and say where the rule applies. On a decision they can be lines and say which code carries the decision out; lines on a rule are refused with `rule-with-lines`. A note can have `paths` too, and then the first-touch text for that file counts the note and prints the command that lists it. [What a session receives](what-a-session-receives.md#at-first-touch-of-a-file) lists the tool calls that count as a first touch in each agent, and when a session gets each text.

There is no type for a question or for a log entry. A question is a line in its task, and the log is part of the task's file.

## A record file

A record is a UTF-8 file. Its frontmatter sits between two lines of three hyphens and is a flat YAML mapping with one-line values. `paths` and `links` are lists with one item per line, and `tags` is a single line of words separated by commas. An item of `paths` that has a checksum is a mapping with the keys `path` and `checksum` ([Bindings](bindings.md#paths-and-lines)). Nothing nests deeper than that, so any YAML library can read a record.

<!-- fixture: webhook-delivery -->

<!-- output -->
```text
$ cat .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
---
title: Every failed attempt is retried except a 410
author: Imke Thornapple
created: 2026-12-01
paths:
  - path: src/retry.ts#L5-L11
    checksum: "0084667801219880"
---
Every status other than a 2xx and 410 is retried on the backoff, 4xx included, and so is an attempt that got no answer. Customers' endpoints answer 404 and 401 for minutes while they deploy, and a delivery that took those as final lost the event. Only 410 Gone disables the endpoint at once.
```

A value that YAML would read as something else needs double quotes: a title with a colon and a space in it, for example, or a pattern that begins with `*`. If you write one by hand without the quotes, the check reports `bad-frontmatter`. `anb add` writes the quotes itself. It also quotes a checksum made only of digits, which `anb` reads with or without them.

Everything after the second `---` is the body. In a task, `anb` reads its checkboxes as steps and the dated list items at its end as the log ([Tasks](tasks.md#steps-and-log)). In any record, it reads a bare record name as a mention ([References and links](#references-and-links)).

## Built-in fields

`title`, `author` and `created` are required on every record. A field on a type it isn't allowed on is `misplaced-field`.

You can change any field in an editor afterwards, and `anb check` validates the result. [Settings](settings.md#environment-variables) defines the environment variables `ANB_AUTHOR` and `ANB_AGENT` that appear below.

### `title`

- On: every type
- What it holds: one line, the one a reader sees before opening the file
- Who writes it: the second argument of `anb add`
- What reads it: every listing, the session-start list of rules, the first-touch text

### `author`

- On: every type
- What it holds: a person's name
- Who writes it: `anb add`: `ANB_AUTHOR` when it is set, otherwise git's `user.name`; with neither it refuses with `no-author`
- What reads it: `list --author`, `show`

### `agent`

- On: every type
- What it holds: the agent that wrote the record, such as `claude-code` or `codex`
- Who writes it: `anb add --agent`, otherwise `ANB_AGENT`, otherwise `codex` in a command Codex runs
- What reads it: `show`

### `created`

- On: every type
- What it holds: a date, `YYYY-MM-DD`
- Who writes it: `anb add`, from the machine's clock
- What reads it: listings

### `tags`

- On: every type
- What it holds: words of lowercase letters, digits and hyphens
- Who writes it: `anb add --tag`
- What reads it: `list --tag`; a tag means nothing to agent-notebook

### `task`

- On: every type
- What it holds: the name of a task; on a task, its parent
- Who writes it: `anb add` fills in the current task unless `--no-task` is given; `--task` names another
- What reads it: `show` on the task lists the records that name it, and `close` can archive them

### `paths`

- On: rule, decision, note
- What it holds: bindings
- Who writes it: `anb add --path`, `anb bind`, `anb check --fix`
- What reads it: `check`, the first-touch text, `list --path`, Claude Code's own rule loading

### `links`

- On: every type
- What it holds: record names, URLs and paths of the repository
- Who writes it: `anb add --link`
- What reads it: `show`, `check`

### `supersedes`

- On: rule, decision, note
- What it holds: the name of the record this one replaces
- Who writes it: `anb add --supersedes`
- What reads it: `check`, and `show` on either record

### `assignee`

- On: task
- What it holds: a person's name
- Who writes it: `anb start` when the task has none; `anb add --assignee`
- What reads it: `list --assignee`, the session-start text

### `branch`

- On: task
- What it holds: a git branch
- Who writes it: `anb start`
- What reads it: the session that looks for its current task

## Declared fields

You can add fields of your own, and so can a method's skill, by declaring them in `config.toml`. `on` names the types that may have the field. `values` is optional: with it, the field takes only the listed values, and without it, any one-line value.

```toml
[fields.priority]
on = ["task"]
values = ["0", "1", "2"]
```

A field's name consists of lowercase letters, digits and hyphens, begins with a letter, and can't be the name of a built-in field. `anb check` holds a declared field to its declaration just as it holds a built-in one. A field on a type outside `on` is `misplaced-field`, and a value outside `values` is `bad-value`. A field that is neither built in nor declared is `unknown-field`, which is an error, so a mistyped name doesn't pass. Here a task written by hand has the field's name misspelled:

<!-- fixture: webhook-delivery -->
<!-- run: printf '\n[fields.priority]\non = ["task"]\nvalues = ["0", "1", "2"]\n' >> .agent-notebook/config.toml -->
<!-- run: printf -- '---\ntitle: Show when the next attempt is due\nauthor: Imke Thornapple\ncreated: 2026-12-01\npriorty: 1\n---\nThe dashboard shows, for a delivery that waits, when its next attempt is due.\n' > .agent-notebook/tasks/task.show-when-the-next-attempt-is-due.md -->

<!-- output -->
```text
$ anb check
error[unknown-field]: `priorty` is not a field
 --> .agent-notebook/tasks/task.show-when-the-next-attempt-is-due.md:5:1
  |
5 | priorty: 1
  | ^^^^^^^ neither built in nor declared in config.toml
  |
  = help: a declared field has a similar name: `priority`

     Summary 5 records, 3 bindings: 1 error, 0 warnings
```

Once the name is corrected, the field is stored, printed and selected like any other. agent-notebook attaches no meaning to it: what a priority of 1 means is up to you.

<!-- run: perl -pi -e 's/^priorty:/priority:/' .agent-notebook/tasks/task.show-when-the-next-attempt-is-due.md -->

<!-- output -->
```text
$ anb list tasks --field priority=1
task.show-when-the-next-attempt-is-due  Show when the next attempt is due
1 task
```

To write a declared field from the command line, use `anb add --field priority=1`. A skill can bring its own declarations through `extends`, which names a settings file the skill ships ([Settings](settings.md#extended-files)).

## Names

A record's name has the form `<type>.<slug>`: the type the record was created as, a dot, and a slug of lowercase letters, digits and hyphens. A file under `.agent-notebook/` with any other kind of name is `bad-name`.

`anb add` derives the slug from the title. It lowercases ASCII letters, keeps digits, turns every other run of characters into a single hyphen, and cuts at a word to stay within `add.slug-max-bytes`. The same title always gives the same name: there's no counter and no random suffix. If you want a shorter handle than the title gives, pass `--name <slug>`.

A name is unique across the working set, the archive and `local/`, and two files with the same name are `duplicate-name`. A name also never changes. Archiving a record moves the file and keeps the name. So does moving the file into another type's directory: a file named `task.something.md` in `notes/` is a note and is checked as a note, and every mention of it still resolves. A name may also begin with `question.`, because format 1 had questions and `anb migrate` files them as notes that keep their names.

If two branches each add a record with the same name, they meet in git as an add/add conflict on one file.

## References and links

A record can refer to another record through the `task` field, the `supersedes` field, an item of `links` that is a record name, or a bare name in the body. A name inside backticks in the body is a quotation and refers to nothing. `anb check` resolves every reference against both the working set and the archive, so a reference to an ended record still resolves.

| A reference that names no record | Is reported as |
|---|---|
| in `task`, `supersedes` or `links` | `missing-record`, an error |
| a bare name in the body | `missing-mention`, a warning |

An item of `links` says by its form what it is:

| An item that | Is | What `anb check` does with it |
|---|---|---|
| contains `://` | a URL | nothing; `anb` never opens a URL |
| reads `<word>.<slug>` with one of the words `task`, `rule`, `decision`, `note` or `question` | a record name | the record must exist |
| is anything else | a path from the root of the repository | the path should exist, or it is `missing-link`, a warning |

If a file in the repository has a name that looks like a record name, such as `note.txt` in the root, link it as `./note.txt`.

A link points a reader somewhere. It never brings a record into a session, and a linked path that has gone is a warning, where a bound path that has gone is an error. That's why a task names the code it's about to change with a link and not with a binding: a checksum over code that the task exists to change would fail by design. A permalink to lines in another repository belongs in `links` as well. `anb check` reads only the files of this repository, so it gives the same answer offline, on every machine and in CI.

A committed record can't refer to a record or a path under `local/`. The check reports `local-reference`, because the reference would be broken in every other clone.

## How a record ends

A rule, a decision or a note ends when a newer record supersedes it, or when it's archived because it no longer applies. A task ends with `anb close` ([Tasks](tasks.md#closing-a-task)).

Rewording a record doesn't end it. Edit its file, and the record keeps its name, its author and its date, while git keeps the earlier text. Supersede a record when the team now decides something else.

`anb add --supersedes <name>` writes the new record with a `supersedes` field and moves the old one to the archive, all in one command. Only the new record has the field, and `anb show` prints the link on both. In this example the team records the new decision before anyone has changed the code, so `src/retry.ts` still retries a 404:

<!-- fixture: webhook-delivery -->

<!-- output -->
```text
$ anb add decision "A 404 for a whole day disables an endpoint" --supersedes decision.every-failed-attempt-is-retried-except-a-410 --body "Every status other than a 2xx is still retried, and a 410 still disables the endpoint at once. An endpoint that answered 404 to every attempt for 24 hours is disabled too. A deploy answers 404 for minutes, never for a day."
       Added decision.a-404-for-a-whole-day-disables-an-endpoint
             .agent-notebook/decisions/decision.a-404-for-a-whole-day-disables-an-endpoint.md
             author: Alice Baker (git user.name)
    Archived decision.every-failed-attempt-is-retried-except-a-410
$ anb show decision.every-failed-attempt-is-retried-except-a-410
decision.every-failed-attempt-is-retried-except-a-410
  type: decision
  file: .agent-notebook/archive/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
  bound to: src/retry.ts#L5-L11
  superseded by: decision.a-404-for-a-whole-day-disables-an-endpoint

---
title: Every failed attempt is retried except a 410
author: Imke Thornapple
created: 2026-12-01
paths:
  - path: src/retry.ts#L5-L11
    checksum: "0084667801219880"
---
Every status other than a 2xx and 410 is retried on the backoff, 4xx included, and so is an attempt that got no answer. Customers' endpoints answer 404 and 401 for minutes while they deploy, and a delivery that took those as final lost the event. Only 410 Gone disables the endpoint at once.
```

`anb archive <name>...` moves records to the archive without a successor, and tells you which records in the working set still refer to each one. `anb restore <name>...` moves them back. Both commands move the file unchanged: same name, same fields, same body. A record under `local/` goes to `local/archive/`.

What changes for a record in the archive:

- No text a session receives lists it any more.
- Its bindings are frozen: the check no longer compares them with the code.
- Its file is still checked for its frontmatter and its name, so the archive stays readable.
- Its own references may name records that have since gone. References to it from the working set still resolve, and `anb show` marks it as archived.
- `anb list --archive` lists it alongside the working set.

A record that's still in the working set although another record supersedes it is `superseded`; [Check](check.md#repairs-that-need-no-judgement) says what `anb check --fix` does with it. Two records that supersede the same one are `superseded-twice`, and a chain of `supersedes` that leads back to its start is `cycle`. [Messages](messages.md#diagnostics) has the text and the repair for every diagnostic on this page.
