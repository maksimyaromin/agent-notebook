---
title: Records and files
description: 'The directory tree of a notebook, the four types of record, their fields, names, links and bindings, and the checksum of bound lines.'
---

A notebook is a directory of Markdown files, one record per file, committed with the code. This page is the format that `anb check` enforces. Every notebook has the same format, whatever its settings and whatever is installed.

## The directory tree

```text
.agent-notebook/
├── config.toml                  the notebook's settings
├── .gitignore                   one line: local/
├── tasks/
│   └── task.show-the-discount-on-the-receipt.md
├── rules/
│   ├── rule.prices-are-integers-in-cents.md        a rule for every session
│   └── rule.refunds-go-to-the-card-that-paid.md    a rule for the files under src/payments/
├── decisions/
│   └── decision.discounts-apply-to-the-cart-total.md   bound to eight lines
├── notes/
│   └── note.gift-cards-never-expire.md
├── archive/                     ended records: the same four directories, the same file names
└── local/                       ignored by git; this machine only
    ├── config.toml              this machine's settings
    ├── files/
    │   └── task.show-the-discount-on-the-receipt/    working files of that task
    ├── tasks/  rules/  decisions/  notes/          personal records, the same format
    ├── archive/                 ended personal records
    └── state/
        ├── task                 the current task of this working tree
        ├── lock                 taken by a command while it writes
        └── sessions/<id>        one session: its task, and the records already delivered to it

.claude/rules/agent-notebook -> ../../.agent-notebook/rules     written only by anb setup --rules native

~/.agent-notebook/               the global notebook: the same layout
```

The directory is the type. The file name is the record's name followed by `.md`. A record in `archive/` has ended: no text delivers it and its bindings are not checked. Nothing under `local/` is committed, and a record under `local/` is archived to `local/archive/`. The working files of a task live in `local/files/<task>/`, where `anb show` lists them.

## Records

### The four types

Each type exists because the tool does something for it that it does for no other type.

| Type | What the tool does for this type only | What it is |
|---|---|---|
| `task` | keeps a log, can be the current task of a working tree, is closed with an outcome | a piece of work: the goal, the steps, the log |
| `rule` | lists it for every session in its scope without being asked: its title when a session starts, and again when a file it names is first touched | a standing instruction for whoever works here |
| `decision` | delivers it when a file it is bound to is first touched; it may be bound to lines | a choice that was made, and why |
| `note` | never delivers it on touch; it is found by search, and by the match on a message where `delivery.prompt` is on | a fact, a term or an idea worth keeping |

A rule and a decision are both decisions in the everyday sense. They are two types because the tool treats them differently:

| | Rule | Decision |
|---|---|---|
| Directory | `rules/`, the one directory a harness can be pointed at | `decisions/` |
| Reaches a session | always, in its scope: every session when it names no path, every session that touches a matching file when it does | when a file it is bound to is first touched, when someone searches, or, where `delivery.prompt` is on, when a person's message matches its name or title |
| Who delivers it | anb's session-start and first-touch texts, the same in every harness; Claude Code's own rule loading when the notebook is set up for it | anb's first-touch and prompt texts |
| Binding | patterns only: a rule's paths are its scope | patterns or lines: a decision's lines are the code that carries it out |
| Counted by the check | the title lines of the rules without paths are limited by `session-start.rules-max-characters` | no limit |

A rule's file is also a valid rule file of Claude Code: its `paths` list is in the pattern syntax Claude Code reads, and its body states the rule. A team can therefore switch to Claude Code's own rule loading with `anb setup --rules native` without changing a record. This is why a rule's binding has no lines and no checksum.

There is no type for a question: a question is a line in its task. There is no type for a log entry: the log is part of the task file.

### The file

A record is a UTF-8 Markdown file: a frontmatter block between two `---` lines, then the body. The frontmatter is a flat YAML mapping of one-line values. Two fields are lists written as block sequences, `paths` and `links`, and `tags` is one comma-separated line. An item of a list is a one-line value, with one exception: an item of `paths` that carries a checksum is a mapping of two keys, `path` and `checksum`. Nothing nests deeper. A value that YAML would misread is written in double quotes, such as a title that holds a colon and a space, or a pattern that begins with `*`. Any YAML library reads a record.

The frontmatter of a rule has to be valid YAML for a second reason. Claude Code reads a rule file's `paths` from it, and Claude Code's documentation of memory (read on 2026-12-03) says that it loads a rule whose YAML does not parse as if the rule had no `paths`. `anb check` reports a frontmatter that a YAML parser would reject as `bad-frontmatter`.

A rule for every session. The body states the rule in its first paragraph and gives the reason after it.

```markdown
---
title: Prices are integers in cents
author: Alice Baker
agent: claude-code
created: 2026-12-01
tags: money
---
A price, a discount or a total is a whole number of cents.

A float loses a cent in the sum of a long cart, and the payment provider takes amounts in cents.
```

A rule for the files under one directory:

```markdown
---
title: Refunds go to the card that paid
author: Bob Carter
created: 2026-11-20
tags: payments
paths:
  - src/payments/**
links:
  - https://example.com/payment-provider/refunds
---
A refund is sent to the card of the original payment, never to another card or to store credit unless the customer asks.
```

A decision bound to eight lines of `src/cart.js`, written by `anb add` while a task is the current task:

<!-- fixture: shop -->
<!-- run: anb setup --agent none --ci none -->
<!-- run: anb add task "Show the discount on the receipt" && anb start receipt discount -->
<!-- run: anb add decision "Discounts apply to the cart total" --path 'src/cart.js#L1-L8' --agent claude-code --body "The discount is computed on the subtotal and rounded once. Rounded on each line, it gains or loses a cent on a long cart." -->

<!-- output -->
```text
$ cat .agent-notebook/decisions/decision.discounts-apply-to-the-cart-total.md
---
title: Discounts apply to the cart total
author: Alice Baker
agent: claude-code
created: 2026-12-01
task: task.show-the-discount-on-the-receipt
paths:
  - path: src/cart.js#L1-L8
    checksum: 08899d16d90d992e
---
The discount is computed on the subtotal and rounded once. Rounded on each line, it gains or loses a cent on a long cart.
```

A note:

```markdown
---
title: Gift cards never expire
author: Bob Carter
created: 2026-11-24
tags: gift-cards, term
---
A gift card keeps its balance until it is spent. The checkout shows the balance and takes it before the card payment.
```

A task. The body is free Markdown. The checkboxes are its steps, and the dated list items at its end are the log. `priority` is a field the team declared.

```markdown
---
title: Show the discount on the receipt
author: Alice Baker
agent: claude-code
assignee: Alice Baker
created: 2026-12-01
branch: feat/receipt-discount
tags: receipt
priority: 2
links:
  - decision.discounts-apply-to-the-cart-total
  - https://example.com/tracker/SHOP-142
  - src/receipt.js
---
The receipt shows the total alone, and customers ask what the discount was.

Done when the receipt prints the subtotal, the discount and the total, each on its own line.

- [x] the receipt prints the subtotal
- [ ] the receipt prints the discount and the total

- 2026-12-01 Alice Baker/claude-code: The subtotal line is in; the discount line waits for the rounding test.
```

### The built-in fields

Every field is kept because something reads it and nothing else can supply it. The column "Writes" names the command that sets the field. Any editor may change a record as well, and `anb check` validates the result.

| Field | On | Required | Form | Writes | Reads | Why it is stored |
|---|---|---|---|---|---|---|
| `title` | all | yes | one line, of any length | `add` | every listing; the session-start list of rules; the match on a message | It is the one line a reader gets before deciding to open the file. |
| `author` | all | yes | a person's name | `add`, from git's `user.name` | `list --author`, `show`, a person judging a statement by its source | After a squash merge, a bulk rewrite or for a record under `local/`, git can no longer say who wrote the record. |
| `agent` | all | no | a harness name, such as `claude-code` or `codex` | `add`, from `--agent`, else `ANB_AGENT` | `show`, a person judging a statement by its source | No other place records which harness wrote a statement. |
| `created` | all | yes | `YYYY-MM-DD` | `add` | listings, the match on a message | A squash or a rebase gives the commit the date of the merge, and a record under `local/` has no commit. |
| `tags` | all | no | words of `[a-z0-9-]+`, comma-separated | `add --tag` | `list --tag`, people | Grouping that belongs to the team. The tool attaches no meaning to a tag. |
| `task` | all | no | the name of a task | `add --task`; `add` fills it with the current task | `show <task>` lists the task's records; `close --with-records` archives them | It links a record to the work it came from. On a task it names the parent task. |
| `paths` | rule, decision, note | no | a list of bindings; on a rule, patterns only | `add --path`, `bind`, `check --fix` | `check`; delivery on touch; Claude Code's rule loading; `list --path` | It says which code or document the record is about, in a form a program can check. |
| `links` | all | no | a list; each item is a record name, a URL or a path in the repository | `add --link` | `show`, `check` | A pointer to anything else the record stands on: another record, a ticket, a pull request, a document. |
| `supersedes` | rule, decision, note | no | the name of a record | `add --supersedes` | `check`; `show` on either record | The one edge that says a statement was replaced. It is written on the new record only. |
| `assignee` | task | no | a person's name | `start` sets it when empty; `add --assignee` | `list --assignee`, the session-start text | Who works on a task is a different fact from who wrote it. |
| `branch` | task | no | a git branch name | `start`, when `start.record-branch` is on | the session-start text finds the current task of a checked-out branch on any machine | A colleague's agent, or the same agent after a clear, finds the task without being told. |

`anb add` asks git for `user.name` and writes the answer into `author`. `ANB_AUTHOR` replaces it where git's name is not the right one, such as a shared build account. When neither is set, `add` refuses with `no-author`.

A notebook migrated from format 1 loses some fields. Each fact they held is somewhere else:

| Format 1 field | Where its fact is |
|---|---|
| `id`, `type` | the file name is the name, and the directory is the type |
| `state` | a record in the working set is in force, and a record in `archive/` has ended; a task in `tasks/` is open, and a task in `archive/tasks/` is closed |
| `kind` | a rule is a type; the kind of a note becomes a tag |
| `updated` | `git log -1 -- <file>` |
| `superseded-by` | the `supersedes` of the newer record; `show` prints both sides |
| `from` | `task` when the origin is a task, otherwise a link |
| `resolved-by` | a link |
| `priority`, `blocked-by`, `to`, `hold`, `hold-until`, `reason`, `review-by`, `closed` | the same field under the same name, declared in `config.toml` by `anb migrate` |

### Declared fields

A team, or a methodology's skill, adds fields by declaring them in `config.toml`:

```toml
[fields.priority]
on = ["task"]
values = ["0", "1", "2", "3", "4"]

[fields.blocked-by]
on = ["task"]

[fields.review-by]
on = ["rule", "decision"]
```

| Key | Required | Meaning |
|---|---|---|
| `on` | yes | the types that may carry the field |
| `values` | no | the values the field may take; without it the field takes any one-line value |

A field's name is `[a-z][a-z0-9-]*` and is not the name of a built-in field. `anb check` validates a declared field as it validates a built-in one: on a type outside `on` it reports `misplaced-field`, and a value outside `values` is `bad-value`. A field that is neither built in nor declared is `unknown-field`, an error, so a mistyped name is caught.

The tool stores, validates, prints and filters a declared field and attaches no meaning to it: `anb add --field priority=2` writes it, `anb show` prints it, and `anb list tasks --field priority=0` selects by it. What a priority means is the methodology's. A skill brings its fields with `extends`, which names a settings file the skill ships ([Configuration](configuration.md)).

A declared field has no prefix such as `x-`. RFC 6648 (June 2012) deprecated that convention for application protocols: a name that began as an experiment and became a standard kept its `X-` form, and software had to accept both names from then on. A field that one team declares and that becomes built in later keeps its name, and no record is rewritten. The declaration catches a mistyped name, which was the job the prefix did.

## Names

A record's name is `<type>.<slug>`: the type the record was created as, a dot, and a slug of `[a-z0-9-]+`. The file is `<name>.md`.

`anb add` derives the slug from the title: lowercase ASCII letters and digits, every other run of characters one hyphen, cut at a word within 64 characters. The same title always gives the same name: there is no random suffix and no counter. `--name <slug>` gives a record a shorter handle than its title.

A name is unique across the working set, the archive and `local/`. It never changes: archiving moves the file and keeps the name, and so does moving a record to another type's directory. A rule migrated from format 1 therefore lives in `rules/` under a name that begins with `decision.`, and every mention of it keeps working.

Two branches that create the same name meet as an add/add conflict in git: both wrote about the same thing, and one of them renames its file or the two become one record.

A name is readable so that a mention explains itself where a reader meets it: in the body of another record, in a field, in `ls rules/`, in the header a harness prints over a rule file and in the file list of a pull request.

## References and links

Records refer to each other in four places: the `task` and `supersedes` fields, a link that is a record name, and a bare name in a body. A name inside backticks is a quotation. `check` resolves every reference against the working set and the archive. A committed record may not refer to a record or a path under `local/` (`local-reference`).

`links` is a plain list, and the form of an item says what it is:

```yaml
links:
  - decision.discounts-apply-to-the-cart-total
  - https://example.com/tracker/SHOP-142
  - src/receipt.js
```

| An item that | Is | What `check` does |
|---|---|---|
| contains `://` | a URL | nothing: `check` never opens a URL |
| has the form `<word>.<slug>` with one of the words `task`, `rule`, `decision`, `note`, `question` | a record name | the record must exist: `missing-record`, an error |
| is anything else | a path in the repository, relative to its root | the path should exist: `missing-link`, a warning |

A file whose own name has the form of a record name, such as `note.txt` in the root, is written `./note.txt`.

A link is a pointer for the reader. It differs from a binding in two ways: a link never causes delivery, and a link whose path is gone is a warning where a binding is an error. A task names the code it is changing with links, because a checksum of code that the task exists to change would fail by design.

### Code in another repository

A link may be a permalink to lines in another repository, such as `https://github.com/<owner>/<repository>/blob/<commit>/<path>#L10-L20`. `check` neither fetches it nor compares it with anything. The check reads only this repository's files, so it runs offline and gives the same answer on every machine and in CI. A record about code in another repository is checked in that repository's own notebook, and a link from here points at it. An item of `paths` that is a URL is refused with `bad-binding`.

## Bindings

A binding is one item of a record's `paths` list. It names a path or a pattern, or a range of lines in one file together with their checksum.

```yaml
paths:
  - path: src/cart.js#L1-L8
    checksum: 08899d16d90d992e
  - src/payments/**
  - "**/*.test.js"
```

| The binding is | The item is | It has |
|---|---|---|
| a file, a directory or a pattern | a string | one value |
| a range of lines in one file | a mapping with the keys `path` and `checksum` | two values, each under its name |

An item with one value is that value as a string, and an item with several values is a mapping that names each of them. The lines stay inside the path: `#L1-L8` is the fragment GitHub puts in a link to those lines, and `#L5` names one line. The checksum is sixteen lowercase hexadecimal digits. A person or an agent writes the path, and anb writes the checksum.

Some items are not bindings in their final form, and `check` says so:

| The item | Reported as | Repair |
|---|---|---|
| a string with lines, such as `src/cart.js#L1-L8`, or a mapping whose `path` has lines and that has no `checksum` | `no-checksum` | `anb check --fix` writes the mapping with both keys |
| a mapping whose `path` has no lines, or that has a key other than `path` and `checksum` | `bad-binding` | an edit |
| a string that holds a path and a second value after a space | `bad-binding` | an edit |
| a pattern that ends in a slash, such as `src/payments/` | `bad-binding` | `anb check --fix` writes `src/payments/**` |

A pattern is relative to the repository root and uses `/`. It is written in the syntax Claude Code reads in the `paths` of a rule file, which is a `.gitignore` line without negation and with brace expansion:

| Pattern | Matches |
|---|---|
| `src/cart.js` | that file |
| `src/payments/**` | every file under that directory |
| `src/components/*.tsx` | `.tsx` files directly in that directory |
| `*.md` | `.md` files anywhere in the repository |
| `/*.md` | `.md` files in the repository root |
| `src/**/*.{ts,tsx}` | both extensions, at any depth under `src/` |

A plain path is the simplest pattern: it matches itself. A directory is written as a glob, `src/payments/**`, and `anb add` and `anb bind` append `/**` when the path they are given is a directory. A pattern that begins with `*`, `[` or `{` is written in double quotes, because YAML reads those characters at the start of a value as its own syntax.

The record holds no copy of the code and no revision.

| Form | What it promises | Checked how |
|---|---|---|
| a pattern | it matches at least one file | a match against the files git lists; for a plain path, one lookup in the file system |
| a file with lines | lines with this checksum exist in that file | [the check of one binding](#the-check-of-one-binding) |

Every form also sets where the record is delivered: to a session that touches a file the pattern matches, or the file of the lines.

A rule takes patterns only. A rule's paths say where the instruction applies, and a harness that loads rule files reads them as patterns. A statement that stands on particular lines of code is a decision, and `add` and `check` say so when a rule is given lines (`rule-with-lines`).

### What the checksum covers

The checksum covers every character of the bound lines except three: the line endings, whitespace at the end of a line, and indentation that the whole range shares. These changes leave it unchanged:

- lines are added or removed above the range, and its line numbers shift;
- the range moves to another place or another file;
- the whole range is indented or dedented by the same whitespace, as when a function moves into a module or is wrapped in a block;
- line endings change between LF and CRLF, or trailing whitespace is stripped.

Any other change gives a different checksum: a changed token, a changed comment, changed spacing inside a line, a line joined or split, an inserted blank line, one line indented differently from its neighbours. The last case matters in Python, YAML and Makefiles, where the indentation of one line changes the meaning. The [conformance vectors](#conformance-vectors) pin each case on seven lines of a Rust file:

| Change | Checksum |
|---|---|
| none | `0e574e0c0e6a14d3` |
| the seven lines indented by four spaces, or by a tab | `0e574e0c0e6a14d3` |
| CRLF line endings | `0e574e0c0e6a14d3` |
| two lines inserted above, so the range is now lines 3 to 9 | `0e574e0c0e6a14d3` |
| `from_secs(2)` becomes `from_secs(5)` | `0ac859eabf68986d` |
| one line alone indented by four spaces | `04ca0fd0e7383111` |
| a second space before each `=` | `1d88b55b8ed39a82` |
| a second blank line inside the range | `15e4004c36904239` |

The rule involves no programming language: no lexer, no table of comment characters, no list of file types. A change it does not cover is reported as `modified`, and a person or an agent confirms the record with one command. The check never accepts a changed text as unchanged. [Measurements](measurements.md#how-strict-the-checksum-is) gives the share of `modified` reports that change whitespace only.

Shared indentation stays irrelevant when the indentations of neighbouring lines are related: one is the other with characters added. That always holds with spaces only, with tabs only, and with tabs followed by spaces. Where a space and a tab are mixed in another order, the definition below writes the absolute indentation, so a shared shift changes the checksum.

### The checksum

A second implementation that follows this definition produces the same digits.

The input is the bytes of a file and a range of lines `first..last`, numbered from 1. Lines are separated by LF.

1. From each line of the range, remove trailing spaces, tabs and carriage returns. A line that is then empty is a blank line. The first and the last line of the range must not be blank; `add` and `bind` trim the range until they are not.
2. Split each remaining line into its indentation `w` (the leading run of spaces and tabs) and its text `t`.
3. Give each non-blank line an indentation step that compares `w` with `u`, the indentation of the previous non-blank line of the range:
   - the first line of the range: `=`
   - `w` equals `u`: `=`
   - `w` extends `u`: `>` followed by the added characters
   - `u` extends `w`: `<` followed by the removed characters
   - otherwise: `!` followed by `w`
4. The value of a non-blank line is the first eight bytes of SHA-256 over the step, one zero byte and `t`, read as a big-endian integer and reduced modulo `p = 2^61 − 1`. The value of a blank line is the first eight bytes of SHA-256 over the empty input, read and reduced the same way: 265928168328403995.
5. The checksum of the range is the polynomial `v1·B^(n−1) + v2·B^(n−2) + … + vn` modulo `p`, where `B = 145813207840665506`. `B` is the first eight bytes of SHA-256 over the ASCII text `agent-notebook/2`, read the same way, so the constant is derived and the format version is part of every checksum.
6. Write the result as sixteen lowercase hexadecimal digits.

Step 3 makes shared indentation irrelevant and one line's indentation significant. Step 5 is a Karp-Rabin fingerprint over the values of the lines. Each value is a SHA-256 output, so two different ranges of equal length collide with a probability of about `1/p`, which is 4·10⁻¹⁹. The checksum guards against accidents. A person who edits a record by hand is visible as a line in a diff.

### Finding the lines again

When the lines are no longer where the record says, anb looks for a window of the same number of lines with the same checksum. The polynomial of step 5 rolls: moving the window down one line costs one multiplication, one subtraction and one addition, whatever the window's length. One pass over a file therefore tests every window in time proportional to the file's length, against all wanted checksums of that length at once. Broken bindings of different lengths take one pass for each length. The search runs only for bindings that failed in place, so a clean check never pays for it. [Measurements](measurements.md#the-search-for-moved-lines) gives its cost on a large repository.

The files searched are those git lists (`git ls-files -co --exclude-standard`), without `.agent-notebook/`, and without files that have a zero byte in their first 8,000 bytes. That is the test git itself uses to call a file binary (`FIRST_FEW_BYTES` in its `xdiff-interface.c`, read on 2026-12-03).

### Conformance vectors

The vectors under [`crates/anb-core/tests/vectors/`](https://github.com/maksimyaromin/agent-notebook/tree/main/crates/anb-core/tests/vectors) let a second implementation of the checksum, the search and the patterns prove that it reads bindings as anb does. Each table is tab-separated, a line that begins with `#` is a comment, and a file a row names is in the same directory. The directory's `.gitattributes` sets `-text`, so git keeps every file byte for byte, line ends included.

| Table | A row holds | An implementation passes when |
|---|---|---|
| `checksums.tsv` | a file, the first and the last line of a range, and a checksum | the checksum of those lines is the checksum of the row |
| `locations.tsv` | a file, the number of lines in a window, a wanted checksum, and the first line of each window that has it, as many as there are | the search of the file finds those windows and no other |
| `patterns.tsv` | a pattern, a path relative to the repository root, and `yes` or `no` | the pattern matches the path when the row says `yes`, and only then |

In this repository `cargo test -p anb-core --test checksum --test pattern` reads the three tables.

### The check of one binding

For a binding with lines:

1. Read the file. If lines `first..last` have the checksum, the status is `unchanged`.
2. Otherwise search the same file. If a window has the checksum, the status is `unchanged`: the lines shifted, and `check --fix` rewrites the line numbers. If several windows match, the one nearest the recorded lines counts.
3. Otherwise, or when the file does not exist, search the other files. A match in one place gives `moved`. Matches in several places also give `moved`, and the diagnostic lists three of them and counts the rest.
4. Otherwise the text is nowhere. If the file exists, the status is `modified`. If it does not, anb asks git whether the path was renamed. A renamed file that exists gives `modified` and names the new path. Anything else gives `deleted`.

For a pattern:

1. If it matches at least one file, the status is `unchanged`.
2. Otherwise, when the pattern is a plain path, anb asks git whether the path was renamed, and a rename gives `moved`. When the pattern is a directory, anb asks git the same about the directory: if the commit that emptied it renamed its files into one other directory, the status is `moved` and names that directory.
3. Anything else gives `deleted`: the pattern matches no file.

| Status | Meaning | Level | Repair |
|---|---|---|---|
| `unchanged` | the bound text exists in the bound file, or the pattern matches a file | passes, prints nothing | none; `--fix` refreshes shifted line numbers |
| `moved` | the bound text, or the bound file, is at another path | error | `check --fix` rewrites the binding when there is one candidate |
| `modified` | the bound file exists and the bound text does not | error | a person or an agent reads the record, then `bind` confirms it, or the record is edited, superseded or archived |
| `deleted` | neither the bound file nor the bound text exists, or the pattern matches nothing | error | the same |

The four words are git's own: `git status` prints `modified`, `deleted` and `renamed`, and `git diff --color-moved` speaks of moved lines. `moved` is an error because the path in a binding is also where the record is delivered: a record that names a path that no longer exists would never be delivered. The repair needs no judgment, so one command makes it.

### What git adds to a failing binding

Whether a binding passes never depends on history. History names the commit, and for a binding without lines it tells a rename from a deletion. Without history, a binding without lines whose file is gone is `deleted` with no commit named.

- The record's commit: `git log -1 --format=%H -- <record file>`, the commit that last wrote the record.
- For a missing path: `git log --full-history -1 --format=%H -- <path>` names the last commit that touched the path, which for a missing path is the commit that removed it. `git show -M --name-status --format= <commit>` then prints either a rename or a deletion. When the new path is missing too, anb repeats the two commands on it until a path exists or git reports nothing, and it never asks about a path twice.
- For changed lines: `git log --format='%h %an %ad %s' <record's commit>..HEAD -- <path>` lists the commits that touched the file since. The diagnostic prints the first three and the count.
- The help line prints the command that shows the change: `git diff <record's commit> HEAD -- <path>`.

One run of the check asks git each of these questions once for all the bindings that need it. No git call of the check has a deadline: a call ends when git exits, so the same commit gives the same report on a slow machine and a fast one. `anb hook` alone stops the git calls it started, when its own deadline passes.

### What a binding does not claim

A binding says that the cited text is unchanged. It does not say that the statement is still true. A callee, a type or a configuration value outside the bound lines can change the truth of a claim without touching them, and no check of content can see that. The author chooses the lines that carry the statement, and a second binding covers a second place. A snapshot test makes the same promise.

### Rules at write time

`add` and `bind` refuse a binding that could not be checked later:

- lines that occur more than once in their file (`ambiguous-lines`): a wider range identifies them;
- a range beyond the end of the file (`bad-range`), or a file that does not exist (`no-path`);
- a file with a zero byte in its first 8,000 bytes (`not-text`);
- a path outside the repository or under `.agent-notebook/` (`outside`);
- a pattern that matches no file (`no-match`);
- lines on a rule (`rule-with-lines`).

[Messages](replies.md) lists every diagnostic and refusal with its repair.
