# Messages

Every diagnostic and refusal anb prints, drawn with example values. The `help` lines say how to resolve each.

## Contents

- Diagnostics: no-frontmatter, bad-frontmatter, bad-name, duplicate-name, missing-field, bad-value, misplaced-field, unknown-field, missing-record, missing-mention, missing-link, local-reference, cycle, superseded, superseded-twice, bad-binding, rule-with-lines, no-checksum, moved, modified, deleted, rules-over-limit, shared-branch, bad-config, version-too-old, skill-differs, setup-differs
- Refusals: no-notebook, older-format, newer-format, version-too-old, no-consent, unknown-install, update-failed, shadowed, current-format, uncommitted-changes, no-repository, unfinished-migration, copy-exists, unreadable, unwritable, not-managed, unclosed-block, no-claude-code, no-links, no-author, no-record, duplicate-name, no-task, ambiguous-task, closed-task, archived, not-archived, local-reference, project-reference, not-a-task, no-outcome, no-paths, undeclared-field, bad-value, bad-name, no-path, no-match, outside, bad-range, ambiguous-lines, not-text, rule-with-lines, bad-binding, ambiguous-binding, no-binding

## Diagnostics

What `anb check` and `anb skill --check` print. The command exits 1 when one of them is an error.

### no-frontmatter

```text
error[no-frontmatter]: .agent-notebook/notes/note.git-version-floor.md does not begin with a frontmatter block
--> .agent-notebook/notes/note.git-version-floor.md
 = help: a record begins with a line of three hyphens, its fields, and a second line of three hyphens
```

### bad-frontmatter

```text
error[bad-frontmatter]: the frontmatter is not a list of fields
--> .agent-notebook/notes/note.git-version-floor.md:2:7
 = help: write the value in double quotes
```

### bad-name

```text
error[bad-name]: .agent-notebook/notes/Git version floor.md is not named <word>.<slug>.md
--> .agent-notebook/notes/Git version floor.md
 = help: rename the file; a name is lowercase letters, digits and hyphens after one dot
```

### duplicate-name

```text
error[duplicate-name]: two records are named note.git-version-floor
--> .agent-notebook/notes/note.git-version-floor.md
 = note: .agent-notebook/notes/note.git-version-floor.md
 = note: .agent-notebook/archive/notes/note.git-version-floor.md
 = help: rename one; a name is unique across the working set, the archive and local
```

### missing-field

```text
error[missing-field]: the record has no created
--> .agent-notebook/notes/note.git-version-floor.md
 = help: add the field; `anb add` writes it
```

### bad-value

```text
error[bad-value]: created cannot be "yesterday"
--> .agent-notebook/notes/note.git-version-floor.md:4:9
 = help: correct the value
```

### misplaced-field

```text
error[misplaced-field]: a task has no paths field
--> .agent-notebook/tasks/task.check-asks-git-for-renames.md:6:0
 = help: remove it
```

### unknown-field

```text
error[unknown-field]: `prority` is not a field
--> .agent-notebook/tasks/task.check-asks-git-for-renames.md:6:0
 = help: a declared field has a similar name: `priority`
```

### missing-record

```text
error[missing-record]: no record is named task.check-asks-git-for-moves
--> .agent-notebook/decisions/decision.git-answers-in-two-seconds.md:5:6
 = help: correct the name, or remove the reference
```

### missing-mention

```text
warning[missing-mention]: the body mentions note.git-version-flor, and no record has that name
--> .agent-notebook/decisions/decision.git-answers-in-two-seconds.md:11:39
 = help: correct the name, or put it in backticks if it is a quotation
```

### missing-link

```text
warning[missing-link]: the linked path does not exist
--> .agent-notebook/notes/note.git-version-floor.md:6:4
 = help: correct the path, or remove the link
```

### local-reference

```text
error[local-reference]: a committed record refers to note.my-git-setup, which exists only under local/
--> .agent-notebook/decisions/decision.git-answers-in-two-seconds.md
 = help: add the target to the shared notebook, or remove the reference
```

### cycle

```text
error[cycle]: supersedes forms a cycle
--> .agent-notebook/decisions/decision.git-answers-in-two-seconds.md:6:12
 = note: decision.git-answers-in-two-seconds -> decision.git-answers-in-five-seconds -> decision.git-answers-in-two-seconds
 = help: remove one of these references
```

### superseded

```text
error[superseded]: the record is superseded by decision.git-answers-in-five-seconds and is still in the working set
--> .agent-notebook/decisions/decision.git-answers-in-two-seconds.md
 = help: `anb check --fix` archives it
```

### superseded-twice

```text
error[superseded-twice]: decision.git-answers-in-two-seconds is superseded by two records
--> .agent-notebook/decisions/decision.git-answers-in-five-seconds.md:5:12
::: .agent-notebook/decisions/decision.git-answers-in-ten-seconds.md:5:12
 = help: decide between them, then write one decision that supersedes both, or archive one
```

### bad-binding

```text
error[bad-binding]: this is not a binding
--> .agent-notebook/decisions/decision.git-answers-in-two-seconds.md:7:4
 = help: `anb bind` writes a binding
```

```text
error[bad-binding]: the pattern ends in a slash
--> .agent-notebook/rules/decision.ship-only-paid-orders.md:5:4
 = help: `anb check --fix` rewrites it
```

### rule-with-lines

```text
error[rule-with-lines]: a rule is bound to lines
--> .agent-notebook/rules/decision.ship-only-paid-orders.md:5:4
 = help: bind the rule to the file, or write the statement as a decision
```

### no-checksum

```text
error[no-checksum]: the binding has no checksum
--> .agent-notebook/decisions/decision.git-answers-in-two-seconds.md:7:4
 = help: `anb check --fix` computes it and writes `path` and `checksum`
```

### moved

```text
error[moved]: the bound file was renamed
--> .agent-notebook/decisions/decision.git-answers-in-two-seconds.md:8:10
 = note: renamed in 12e9722 (Ada, 2026-12-08), 70% similar
 = help: `anb check --fix` rewrites the path; read the decision first if the rename changed what it covers
```

```text
error[moved]: the bound lines are in another file
--> .agent-notebook/decisions/decision.git-answers-in-two-seconds.md:8:10
 = help: `anb check --fix` rewrites the binding
```

```text
error[moved]: the bound lines are in 4 files
--> .agent-notebook/decisions/decision.git-answers-in-two-seconds.md:8:10
 = note: crates/anb/src/hook.rs#L40-L46
 = note: crates/anb/src/process.rs#L12-L18
 = note: crates/anb/src/state.rs#L88-L94
 = note: and 1 more place
 = help: `anb bind decision.git-answers-in-two-seconds '<file>#L<first>-L<last>' --replace crates/anb/src/git.rs#L29-L35` names the right one
```

### modified

```text
error[modified]: the bound lines have changed
--> .agent-notebook/decisions/decision.git-answers-in-two-seconds.md:8:10
 = note: crates/anb/src/git.rs changed in 1 commit since the decision was written: 4be1a07 (Ada, 2026-12-09) raise the git deadline to five seconds
 = help: `git diff 3b12d9b HEAD -- crates/anb/src/git.rs` shows the change
 = help: if the decision still holds, run `anb bind decision.git-answers-in-two-seconds 'crates/anb/src/git.rs#L<first>-L<last>'`; otherwise edit it, supersede it or archive it
```

```text
error[modified]: the bound lines have changed, and their file was renamed
--> .agent-notebook/decisions/decision.git-answers-in-two-seconds.md:8:10
 = note: renamed in 12e9722
 = help: if the decision still holds, run `anb bind decision.git-answers-in-two-seconds 'crates/anb/src/process.rs#L<first>-L<last>'`; otherwise edit it, supersede it or archive it
```

### deleted

```text
error[deleted]: the bound file no longer exists
--> .agent-notebook/decisions/decision.git-answers-in-two-seconds.md:8:10
 = help: bind the decision to the code that replaced the file, or archive the decision
```

```text
error[deleted]: the pattern matches no file
--> .agent-notebook/rules/decision.ship-only-paid-orders.md:5:4
 = help: correct the pattern, or archive the rule
```

### rules-over-limit

```text
error[rules-over-limit]: the titles of the rules without paths total 2,310 characters; the limit is 2,000
--> .agent-notebook/rules
 = note: 27 rules have no paths, so every session lists all of them
 = help: bind a rule to the paths it concerns, archive a rule that no longer applies, or raise limits.rules in .agent-notebook/config.toml
```

### shared-branch

```text
warning[shared-branch]: task.check-asks-git-for-renames and task.check-asks-git-for-copies both name the branch feat/check-renames
--> .agent-notebook/tasks/task.check-asks-git-for-renames.md:5:8
 = help: a session on this branch cannot tell which task is current; remove the branch from one
```

### bad-config

```text
warning[bad-config]: delivery.rules cannot be "lists"
--> .agent-notebook/config.toml
 = note: expected one of list, native and off; list applies
 = help: correct the setting
```

```text
warning[bad-config]: limits.rulez is not a setting
--> .agent-notebook/config.toml
 = help: correct the setting
```

### version-too-old

```text
warning[version-too-old]: this notebook requires anb 0.12.0 or newer; this is anb 0.11.4
--> .agent-notebook/config.toml:2
 = note: the check of this anb can differ from the check of anb 0.12.0
 = help: `anb update` installs anb 0.12.0
```

### skill-differs

```text
error[skill-differs]: .claude/skills/anb/SKILL.md differs from what anb skill writes
 |
 = help: `anb skill .claude/skills/anb` writes it
```

### setup-differs

```text
error[setup-differs]: .claude/settings.json differs from what anb setup writes
 |
 = help: `anb setup` writes it
```

## Refusals

What a command prints when it stops before it writes anything. It exits 2.

### no-notebook

```text
error[no-notebook]: no notebook here
 |
 = note: looked for .agent-notebook in /home/ada/anb and above
 = help: `anb setup` creates one
```

```text
error[no-notebook]: no notebook here
 |
 = note: looked for /home/ada/anb/notes
 = help: `anb setup` creates one
```

### older-format

```text
error[older-format]: this notebook is format 1
 |
 = help: `anb migrate --dry-run` shows what migration changes
```

```text
error[older-format]: this notebook is format 1
 |
 = help: `anb migrate --global --dry-run` shows what migration changes
```

### newer-format

```text
error[newer-format]: this notebook is format 3; this anb writes format 2
 |
 = help: install a newer anb
```

### version-too-old

```text
error[version-too-old]: this notebook requires anb 0.12.0 or newer; this is anb 0.11.4
--> .agent-notebook/config.toml:2
 = note: nothing was written; anb show, list, check and context still read the notebook
 = help: `anb update` installs anb 0.12.0: it runs `npm install --global @supolka/agent-notebook@0.12.0`
```

### no-consent

```text
error[no-consent]: anb update installs only with a person's consent
 |
 = note: standard input is not a terminal, so anb cannot ask
 = help: ask the person, then run `anb update --yes`
```

### unknown-install

```text
error[unknown-install]: anb cannot tell how this anb was installed
 |
 = note: /home/ada/src/agent-notebook/target/release/anb
 = help: install anb 0.12.0 the way this one was installed; with npm: `npm install --global @supolka/agent-notebook@0.12.0`
```

### update-failed

```text
error[update-failed]: `npm install --global @supolka/agent-notebook@0.12.0` exited with code 1
 |
 = note: anb is still 0.11.4
 = help: the output above is the package manager's own
```

### shadowed

```text
error[shadowed]: the anb on PATH is still anb 0.11.4
 |
 = note: /usr/local/bin/anb comes first on PATH; npm installed anb 0.12.0 in /home/ada/.local/share/npm/bin
 = help: remove the older anb, or put /home/ada/.local/share/npm/bin before /usr/local/bin on PATH
```

### current-format

```text
error[current-format]: this notebook is format 2 already
```

### uncommitted-changes

```text
error[uncommitted-changes]: .agent-notebook has uncommitted changes
 |
 = note: .agent-notebook/notes/note.git-version-floor.md
 = help: commit the notebook first, so that the migration is one diff that `git restore` undoes
```

### no-repository

```text
error[no-repository]: .agent-notebook is not in a git repository
 |
 = help: commit the notebook first, so that the migration is one diff that `git restore` undoes
```

### unfinished-migration

```text
error[unfinished-migration]: .agent-notebook holds a migration of 0.10 that did not finish
 |
 = note: .agent-notebook/.migrations.tmp/00000002.json
 = help: finish it with 0.10's `anb migrate`, which reads its journal, then migrate again
```

### copy-exists

```text
error[copy-exists]: ~/.agent-notebook.format-1 exists already
 |
 = help: the migration copies the global notebook there before it writes; move the earlier copy aside
```

### unreadable

```text
error[unreadable]: .agent-notebook/notes/note.git-version-floor.md cannot be read
--> .agent-notebook/notes/note.git-version-floor.md
 = note: Permission denied (os error 13)
 = help: make the file readable, then run the command again
```

### unwritable

```text
error[unwritable]: reports/anb-check.sarif cannot be written
--> reports/anb-check.sarif
 = note: No such file or directory (os error 2)
 = help: name a file in a directory that exists and can be written
```

### not-managed

```text
error[not-managed]: .claude/rules/agent-notebook exists and anb did not write it
 |
 = help: add this by hand: .claude/rules/agent-notebook -> ../../.agent-notebook/rules; or move the file away and run the command again
```

```text
error[not-managed]: .git/hooks/pre-push exists and anb did not write it
 |
 = help: add this by hand: anb check || exit 1; or move the file away and run the command again
```

```text
error[not-managed]: .claude/skills/anb/ holds a skill anb did not write
 |
 = note: its SKILL.md has no `managed-by: anb` under `metadata`
 = help: move the directory away and run the command again, or add that line to hand the skill to anb
```

```text
error[not-managed]: .claude/settings.json is not valid JSON
 |
 = help: add this by hand: {"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"anb hook --agent claude-code"}]}]}}
```

```text
error[not-managed]: the hooks in .claude/settings.json are not in the shape the harness documents
 |
 = help: add this by hand: {"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":"anb hook --agent claude-code"}]}]}}
```

### unclosed-block

```text
error[unclosed-block]: AGENTS.md has the line <!-- agent-notebook:begin --> and no line <!-- agent-notebook:end --> after it
 |
 = help: add the line <!-- agent-notebook:end --> where the block ends, or remove the line <!-- agent-notebook:begin -->, then run the command again
```

### no-claude-code

```text
error[no-claude-code]: `--rules native` hands the rules to Claude Code, and Claude Code is not set up here
 |
 = help: `anb setup --agent claude-code --rules native` sets up both
```

### no-links

```text
error[no-links]: git in this clone does not make links
 |
 = note: core.symlinks is false, so git would check each link out as a file that holds its target
 = help: keep the rules as a list, or set core.symlinks to true where the system allows links and run the command again
```

### no-author

```text
error[no-author]: no author
 |
 = note: git user.name is not set and ANB_AUTHOR is empty
 = help: run `git config user.name "<your name>"`
```

### no-record

```text
error[no-record]: no record is named decision.git-answers-in-two-secs
 |
 = note: decision.git-answers-in-two-seconds
 = help: `anb list <text>` finds records
```

### duplicate-name

```text
error[duplicate-name]: a record named decision.git-answers-in-two-seconds exists
 |
 = note: .agent-notebook/decisions/decision.git-answers-in-two-seconds.md
 = help: choose another title, or pass --name
```

```text
error[duplicate-name]: a record named note.git-version-floor exists
 |
 = note: ~/.agent-notebook/notes/note.git-version-floor.md
 = help: keep the record where it is
```

### no-task

```text
error[no-task]: no current task
 |
 = help: `anb start <task>` sets it, or pass --task
```

### ambiguous-task

```text
error[ambiguous-task]: 2 open tasks match "check git"
 |
 = note: task.check-asks-git-for-renames: check names the commit that renamed a bound file
 = note: task.check-asks-git-for-copies: check names the commit that copied a bound file
 = help: run `anb start` with one of these names
```

```text
error[ambiguous-task]: 2 open tasks name the branch feat/check-renames
 |
 = note: task.check-asks-git-for-renames
 = note: task.check-asks-git-for-copies
 = help: run `anb start` with one of these names
```

### closed-task

```text
error[closed-task]: task.check-asks-git-for-renames is closed
 |
 = note: .agent-notebook/archive/tasks/task.check-asks-git-for-renames.md
 = help: `anb show task.check-asks-git-for-renames` prints it; `anb restore task.check-asks-git-for-renames` reopens it
```

### archived

```text
error[archived]: note.git-version-floor is in the archive
 |
 = note: .agent-notebook/archive/notes/note.git-version-floor.md
 = help: `anb restore note.git-version-floor` brings it back to the working set
```

### not-archived

```text
error[not-archived]: note.git-version-floor is not in the archive
 |
 = note: .agent-notebook/notes/note.git-version-floor.md
 = help: `anb show note.git-version-floor` prints it
```

### local-reference

```text
error[local-reference]: 1 committed record refers to note.git-version-floor
 |
 = note: decision.git-answers-in-two-seconds names it in links
 = help: move those records in the same command, or remove the references
```

```text
error[local-reference]: decision.git-answers-in-two-seconds refers to note.my-git-setup, which exists only under local/
 |
 = help: move both: `anb move decision.git-answers-in-two-seconds note.my-git-setup --shared`
```

```text
error[local-reference]: decision.git-answers-in-two-seconds refers to a file under local/
 |
 = note: .agent-notebook/local/files/task.check-asks-git-for-renames/timings.md
 = help: remove the reference; a committed record cannot refer to a file under local/
```

### project-reference

```text
error[project-reference]: decision.git-answers-in-two-seconds is bound to paths of this repository
 |
 = note: crates/anb/src/git.rs#L29-L35
 = help: the global notebook stands in no repository; keep the record here, or remove its paths first
```

```text
error[project-reference]: note.git-version-floor refers to task.check-asks-git-for-renames, a record of this project
 |
 = help: move those records in the same command, or remove the references
```

```text
error[project-reference]: 1 record of this project refers to note.git-version-floor
 |
 = note: decision.git-answers-in-two-seconds mentions it in its body
 = help: move those records in the same command, or remove the references
```

### not-a-task

```text
error[not-a-task]: decision.git-answers-in-two-seconds is a decision
 |
 = help: this command takes a task
```

### no-outcome

```text
error[no-outcome]: a task is closed with an outcome
 |
 = help: pass --outcome "<how it ended>"
```

### no-paths

```text
error[no-paths]: a task has no paths
 |
 = help: name the code with --link; the task's branch and commits say what it changed
```

### undeclared-field

```text
error[undeclared-field]: `priority` is not a declared field
 |
 = note: the declared fields for a task: blocked-by
 = help: declare it under [fields.priority] in .agent-notebook/config.toml
```

### bad-value

```text
error[bad-value]: tags cannot be "Git Speed"
 |
 = note: expected one word of lowercase letters, digits and hyphens
 = help: pass each tag with its own --tag
```

### bad-name

```text
error[bad-name]: "???" gives no name
 |
 = help: pass --name with lowercase letters, digits and hyphens
```

### no-path

```text
error[no-path]: crates/anb/src/gti.rs does not exist
 |
 = help: a path is written from the root of the repository
```

### no-match

```text
error[no-match]: the pattern crates/anb/src/hook/** matches no file
 |
 = help: correct the pattern; it is matched against the files git lists
```

### outside

```text
error[outside]: ../notes.md is outside the repository
 |
 = help: bind a file of the repository, written from its root
```

```text
error[outside]: .agent-notebook/notes/note.git-version-floor.md is inside .agent-notebook
 |
 = help: a record names another record in links
```

### bad-range

```text
error[bad-range]: crates/anb/src/git.rs has 282 lines; the range is L280-L290
 |
 = help: bind lines the file has
```

```text
error[bad-range]: lines 36-37 of crates/anb/src/git.rs are blank
 |
 = help: bind lines that hold text
```

### ambiguous-lines

```text
error[ambiguous-lines]: lines 40-41 of crates/anb/src/git.rs occur 3 times in the file
 |
 = help: bind a wider range
```

### not-text

```text
error[not-text]: anb cannot bind lines of docs/diagram.png
 |
 = note: it contains a zero byte
 = help: bind the file without lines
```

### rule-with-lines

```text
error[rule-with-lines]: a rule is bound to patterns, and this binding has lines
 |
 = help: bind the rule to the file, or add a decision
```

### bad-binding

```text
error[bad-binding]: a URL is not a binding
 |
 = help: pass it with --link
```

### ambiguous-binding

```text
error[ambiguous-binding]: decision.git-answers-in-two-seconds has 2 failing bindings to crates/anb/src/git.rs
 |
 = note: crates/anb/src/git.rs#L29-L35
 = note: crates/anb/src/git.rs#L60-L72
 = help: pass --replace with the lines of the one to replace
```

### no-binding

```text
error[no-binding]: decision.git-answers-in-two-seconds is not bound to crates/anb/src/git.rs#L60-L72
 |
 = note: crates/anb/src/git.rs#L29-L35
 = help: `anb show decision.git-answers-in-two-seconds` prints its bindings
```
