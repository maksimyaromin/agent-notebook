# Messages

Every diagnostic and refusal `anb` prints, drawn with example values. The `help` lines say how to resolve each.

## Contents

- Diagnostics: no-frontmatter, bad-frontmatter, bad-name, duplicate-name, missing-field, bad-value, misplaced-field, unknown-field, missing-record, missing-mention, missing-link, local-reference, cycle, superseded, superseded-twice, bad-binding, rule-with-lines, no-checksum, moved, modified, deleted, rules-over-limit, shared-branch, bad-config, version-too-old, git-failed-reading, skill-differs, setup-differs
- Refusals: no-notebook, older-format, newer-format, version-too-old, no-consent, unknown-install, unsupported-update, update-failed, shadowed, current-format, uncommitted-changes, no-repository, git-failed, unfinished-migration, copy-exists, unreadable, unwritable, not-managed, unclosed-block, no-claude-code, not-claude-config-dir, no-links, no-author, no-record, duplicate-name, no-task, ambiguous-task, closed-task, archived, not-archived, local-reference, project-reference, not-a-task, no-outcome, no-paths, undeclared-field, bad-value, bad-name, no-path, no-match, outside, bad-range, ambiguous-lines, not-text, rule-with-lines, bad-binding, ambiguous-binding, no-binding

## Diagnostics

What `anb check` and `anb skill --check` print. The command exits 1 when one of them is an error.

### no-frontmatter

```text
error[no-frontmatter]: .agent-notebook/notes/note.provider-status-codes.md does not begin with a frontmatter block
--> .agent-notebook/notes/note.provider-status-codes.md
 = help: a record begins with a line of three hyphens, its fields, and a second line of three hyphens
```

### bad-frontmatter

```text
error[bad-frontmatter]: the frontmatter is not a list of fields
--> .agent-notebook/notes/note.provider-status-codes.md:2:8
 = note: expected a value in double quotes
 = help: write the value in double quotes
```

### bad-name

```text
error[bad-name]: .agent-notebook/notes/Provider status codes.md is not named <word>.<slug>.md
--> .agent-notebook/notes/Provider status codes.md
 = help: rename the file; a name is lowercase letters, digits and hyphens after one dot
```

### duplicate-name

```text
error[duplicate-name]: two records are named note.provider-status-codes
--> .agent-notebook/notes/note.provider-status-codes.md
 = note: .agent-notebook/notes/note.provider-status-codes.md
 = note: .agent-notebook/archive/notes/note.provider-status-codes.md
 = help: rename one; a name is unique across the working set, the archive and local
```

### missing-field

```text
error[missing-field]: the record has no created
--> .agent-notebook/notes/note.provider-status-codes.md
 = help: add the field; `anb add` writes it
```

### bad-value

```text
error[bad-value]: created cannot be "yesterday"
--> .agent-notebook/notes/note.provider-status-codes.md:4:10
 = note: expected a date as YYYY-MM-DD
 = help: correct the value
```

### misplaced-field

```text
error[misplaced-field]: a task has no paths field
--> .agent-notebook/tasks/task.handle-timeouts-of-the-payment-provider.md:6:1
 = help: remove it
```

### unknown-field

```text
error[unknown-field]: `prority` is not a field
--> .agent-notebook/tasks/task.handle-timeouts-of-the-payment-provider.md:6:1
 = note: neither built in nor declared in config.toml
 = help: a declared field has a similar name: `priority`
```

### missing-record

```text
error[missing-record]: no record is named task.handle-timeout-of-the-payment-provider
--> .agent-notebook/decisions/decision.a-charge-is-never-retried.md:6:7
 = help: correct the name, or remove the reference
```

### missing-mention

```text
warning[missing-mention]: the body mentions note.provider-status-cods, and no record has that name
--> .agent-notebook/decisions/decision.a-charge-is-never-retried.md:12:5
 = help: correct the name, or put it in backticks if it is a quotation
```

### missing-link

```text
warning[missing-link]: the linked path does not exist
--> .agent-notebook/notes/note.provider-status-codes.md:6:5
 = help: correct the path, or remove the link
```

### local-reference

```text
error[local-reference]: a committed record refers to note.my-provider-test-setup, which exists only under local/
--> .agent-notebook/decisions/decision.a-charge-is-never-retried.md:8:5
 = help: add the target to the shared notebook, or remove the reference
```

### cycle

```text
error[cycle]: supersedes forms a cycle
--> .agent-notebook/decisions/decision.a-charge-is-never-retried.md:6:13
 = note: decision.a-charge-is-never-retried -> decision.a-charge-is-retried-with-a-request-key -> decision.a-charge-is-never-retried
 = help: remove one of these references
```

### superseded

```text
error[superseded]: the record is superseded by decision.a-charge-is-retried-with-a-request-key and is still in the working set
--> .agent-notebook/decisions/decision.a-charge-is-never-retried.md
 = help: `anb check --fix` archives it
```

### superseded-twice

```text
error[superseded-twice]: decision.a-charge-is-never-retried is superseded by two records
--> .agent-notebook/decisions/decision.a-charge-is-retried-with-a-request-key.md:5:13
::: .agent-notebook/decisions/decision.a-charge-is-retried-after-confirmed-failure.md:5:13
 = note: superseded here as well
 = help: decide between them, then write one decision that supersedes both, or archive one
```

### bad-binding

```text
error[bad-binding]: this is not a binding
--> .agent-notebook/decisions/decision.a-charge-is-never-retried.md:8:5
 = note: expected a path or a pattern, or a mapping with `path` and `checksum`
 = help: `anb bind` writes a binding
```

```text
error[bad-binding]: the pattern ends in a slash
--> .agent-notebook/rules/decision.parcel-weights-include-the-packaging.md:6:5
 = note: a directory is written src/shipping/**
 = help: `anb check --fix` rewrites it
```

### rule-with-lines

```text
error[rule-with-lines]: a rule is bound to lines
--> .agent-notebook/rules/decision.parcel-weights-include-the-packaging.md:6:5
 = note: a rule's paths are patterns
 = help: bind the rule to the file, or write the statement as a decision
```

### no-checksum

```text
error[no-checksum]: the binding has no checksum
--> .agent-notebook/decisions/decision.a-charge-is-never-retried.md:8:5
 = note: lines without a checksum
 = help: `anb check --fix` computes it and writes `path` and `checksum`
```

### moved

```text
error[moved]: the bound file was renamed
--> .agent-notebook/decisions/decision.a-charge-is-never-retried.md:8:11
 = note: now src/provider.js
 = note: renamed in 12e9722 (Ada, 2026-12-08), 70% similar
 = help: `anb check --fix` rewrites the path; read the decision first if the rename changed what it covers
```

```text
error[moved]: the bound lines are in another file
--> .agent-notebook/decisions/decision.a-charge-is-never-retried.md:8:11
 = note: now src/provider.js#L12-L18
 = help: `anb check --fix` rewrites the binding
```

```text
error[moved]: the bound lines are in 4 files
--> .agent-notebook/decisions/decision.a-charge-is-never-retried.md:8:11
 = note: src/backup-gateway.js#L3-L9
 = note: src/provider.js#L12-L18
 = note: src/test-gateway.js#L5-L11
 = note: and 1 more place
 = help: `anb bind decision.a-charge-is-never-retried '<file>#L<first>-L<last>' --replace src/gateway.js#L3-L9` names the right one
```

### modified

```text
error[modified]: the bound lines have changed
--> .agent-notebook/decisions/decision.a-charge-is-never-retried.md:8:11
 = note: no lines in the repository have this checksum
 = note: src/gateway.js changed in 1 commit since the decision was written: 4be1a07 (Ada, 2026-12-09) feat: retry a charge with a request key
 = help: `git diff 3b12d9b HEAD -- src/gateway.js` shows the change
 = help: if the decision still holds, run `anb bind decision.a-charge-is-never-retried 'src/gateway.js#L<first>-L<last>'`; otherwise edit it, supersede it or archive it
```

```text
error[modified]: the bound lines have changed, and their file was renamed
--> .agent-notebook/decisions/decision.a-charge-is-never-retried.md:8:11
 = note: now in src/provider.js; no lines have this checksum
 = note: renamed in 12e9722
 = help: if the decision still holds, run `anb bind decision.a-charge-is-never-retried 'src/provider.js#L<first>-L<last>'`; otherwise edit it, supersede it or archive it
```

### deleted

```text
error[deleted]: the bound file no longer exists
--> .agent-notebook/decisions/decision.a-charge-is-never-retried.md:8:11
 = note: deleted in 9d0e2f1 (Ada, 2026-12-10)
 = help: bind the decision to the code that replaced the file, or archive the decision
```

```text
error[deleted]: the pattern matches no file
--> .agent-notebook/rules/decision.parcel-weights-include-the-packaging.md:6:5
 = help: correct the pattern, or archive the rule
```

### rules-over-limit

```text
error[rules-over-limit]: the titles of the rules without paths total 2,310 characters; the limit is 2,000
--> .agent-notebook/rules
 = note: 27 rules have no paths, so every session lists all of them
 = help: bind a rule to the paths it concerns, archive a rule that no longer applies, or raise session-start.rules-max-characters in .agent-notebook/config.toml
```

### shared-branch

```text
warning[shared-branch]: task.handle-errors-of-the-payment-provider names the branch feat/provider-timeouts as well
--> .agent-notebook/tasks/task.handle-timeouts-of-the-payment-provider.md:5:9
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
warning[bad-config]: prompt.max-record is not a setting
--> .agent-notebook/config.toml
 = help: correct the setting
```

### version-too-old

```text
warning[version-too-old]: this notebook requires anb 0.12.0 or newer; running anb 0.11.4
--> .agent-notebook/config.toml:2
 = note: check results may differ with a newer anb
 = help: run `anb update 0.12.0`, then repeat the check
```

### git-failed-reading

```text
warning[git-failed-reading]: git failed in /home/alice/shop, so this answer was built from every file under it, ignored files included, and names no commit
 |
 = note: fatal: .git/index: index file smaller than expected
 = help: run `git status` in the project to see what git reports; once it succeeds, run the command again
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
 = help: run `anb setup`
```

## Refusals

What a command prints when it stops before it writes anything. It exits 2.

### no-notebook

```text
error[no-notebook]: no notebook here
 |
 = note: looked for .agent-notebook in /home/ada/shop and above
 = help: `anb setup` creates one
```

```text
error[no-notebook]: no notebook here
 |
 = note: looked for /home/ada/shop/notes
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
error[version-too-old]: this notebook requires anb 0.12.0 or newer; running anb 0.11.4
--> .agent-notebook/config.toml:2
 = help: run `anb update 0.12.0`
```

### no-consent

```text
error[no-consent]: anb update requires `--yes` without a terminal or with `--json`
 |
 = help: run it at a terminal to be asked, or add `--yes` with a person's consent
```

### unknown-install

```text
error[unknown-install]: anb update does not recognize this install
 |
 = note: this anb is /home/ada/tools/anb
 = help: install `@supolka/agent-notebook@0.12.0` with your package manager
```

### unsupported-update

```text
error[unsupported-update]: anb update does not update cached installs
 |
 = note: this anb is /home/ada/.npm/_npx/3f9a1c/node_modules/@supolka/agent-notebook-linux-x64/bin/anb
 = help: run `npx --yes @supolka/agent-notebook@0.12.0`
```

```text
error[unsupported-update]: anb update does not update installs pinned by a lockfile
--> /home/ada/shop/package-lock.json
 = note: this anb is /home/ada/shop/node_modules/@supolka/agent-notebook-linux-x64/bin/anb
 = help: install `@supolka/agent-notebook@0.12.0` with your package manager in /home/ada/shop
```

```text
error[unsupported-update]: anb update does not change mise configuration
 |
 = note: this anb is /home/ada/.local/share/mise/installs/npm-supolka-agent-notebook/0.10.0/node_modules/.mise/@supolka+agent-notebook-linux-x64@0.10.0/node_modules/@supolka/agent-notebook-linux-x64/bin/anb
 = help: set the version of `@supolka/agent-notebook` to `0.12.0` in your mise configuration
```

### update-failed

```text
error[update-failed]: `npm install --global @supolka/agent-notebook@0.12.0` exited with code 1
```

### shadowed

```text
error[shadowed]: `/usr/local/bin/anb --version` does not print anb 0.12.0
 |
 = note: /usr/local/bin/anb is the first anb on PATH
```

### current-format

```text
error[current-format]: this notebook is format 2 already
 |
 = help: `anb check` checks the notebook
```

### uncommitted-changes

```text
error[uncommitted-changes]: migration would change files that have uncommitted changes
 |
 = note: .agent-notebook/notes/note.provider-status-codes.md
 = help: commit these files first, so that git can undo what the migration changes in them
```

### no-repository

```text
error[no-repository]: .agent-notebook is not in a git repository
 |
 = help: put the project in a git repository and commit it first, so that git can undo what the migration changes in the committed files
```

```text
error[no-repository]: /home/alice/shop is not in a git repository
 |
 = note: `--git-hook` writes the pre-push hook into the repository's git directory, so setup wrote nothing
 = help: put the project in a git repository with `git init`, then run the same setup again; or run setup without `--git-hook`
```

### git-failed

```text
error[git-failed]: migration of .agent-notebook did not start because git failed, so anb cannot tell whether the files the migration changes are committed
 |
 = note: fatal: .git/index: index file smaller than expected
 = help: run `git status` in the project to see what git reports; once it succeeds, run `anb migrate` again
```

```text
error[git-failed]: git failed in /home/alice/shop, so this command did nothing
 |
 = note: fatal: .git/index: index file smaller than expected
 = help: run `git status` in the project to see what git reports; once it succeeds, run the command again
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
error[unreadable]: .agent-notebook/notes/note.provider-status-codes.md cannot be read
--> .agent-notebook/notes/note.provider-status-codes.md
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
error[unclosed-block]: AGENTS.md has the line <!-- agent-notebook:begin --> and no end line after it
 |
 = help: add the line <!-- agent-notebook:end --> where the block ends, or remove the line <!-- agent-notebook:begin -->, then run the command again
```

### no-claude-code

```text
error[no-claude-code]: `--rules native` hands the rules to Claude Code, and Claude Code is not set up here
 |
 = help: `anb setup --agent claude-code --rules native` sets up both
```

### not-claude-config-dir

```text
error[not-claude-config-dir]: ~/tools/claud is not Claude Code's configuration directory: it does not exist
 |
 = note: named by --claude-config-dir
 = note: Claude Code creates .claude.json in its configuration directory when it starts
 = help: correct the directory; `claude auth status` prints the one Claude Code uses as `configDirectory`
```

### no-links

```text
error[no-links]: this clone cannot hold a link
 |
 = note: git's core.symlinks is off
 = help: the list of titles stays; nothing was changed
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
error[no-record]: no record is named decision.a-charge-is-never-retrid
 |
 = note: decision.a-charge-is-never-retried
 = help: `anb list <text>` finds records
```

### duplicate-name

```text
error[duplicate-name]: a record named decision.a-charge-is-never-retried exists
 |
 = note: .agent-notebook/decisions/decision.a-charge-is-never-retried.md
 = help: choose another title, or pass --name
```

```text
error[duplicate-name]: a record named note.provider-status-codes exists
 |
 = note: ~/.agent-notebook/notes/note.provider-status-codes.md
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
error[ambiguous-task]: 2 open tasks match "handle provider"
 |
 = note: task.handle-timeouts-of-the-payment-provider: Handle timeouts of the payment provider
 = note: task.handle-errors-of-the-payment-provider: Handle errors of the payment provider
 = help: run `anb start` with one of these names
```

```text
error[ambiguous-task]: 2 open tasks name the branch feat/provider-timeouts
 |
 = note: task.handle-timeouts-of-the-payment-provider
 = note: task.handle-errors-of-the-payment-provider
 = help: run `anb start` with one of these names
```

### closed-task

```text
error[closed-task]: task.handle-timeouts-of-the-payment-provider is closed
 |
 = note: .agent-notebook/archive/tasks/task.handle-timeouts-of-the-payment-provider.md
 = help: `anb show task.handle-timeouts-of-the-payment-provider` prints it; `anb restore task.handle-timeouts-of-the-payment-provider` reopens it
```

### archived

```text
error[archived]: note.provider-status-codes is in the archive
 |
 = note: .agent-notebook/archive/notes/note.provider-status-codes.md
 = help: `anb restore note.provider-status-codes` brings it back to the working set
```

### not-archived

```text
error[not-archived]: note.provider-status-codes is not in the archive
 |
 = note: .agent-notebook/notes/note.provider-status-codes.md
 = help: `anb show note.provider-status-codes` prints it
```

### local-reference

```text
error[local-reference]: 1 committed record refers to note.provider-status-codes
 |
 = note: decision.a-charge-is-never-retried names it in links
 = help: move those records in the same command, or remove the references
```

```text
error[local-reference]: decision.a-charge-is-never-retried refers to note.my-provider-test-setup, which exists only under local/
 |
 = help: move both: `anb move decision.a-charge-is-never-retried note.my-provider-test-setup --shared`
```

```text
error[local-reference]: decision.a-charge-is-never-retried refers to a file under local/
 |
 = note: .agent-notebook/local/files/task.handle-timeouts-of-the-payment-provider/timings.md
 = help: remove the reference; a committed record cannot refer to a file under local/
```

### project-reference

```text
error[project-reference]: decision.a-charge-is-never-retried is bound to paths of this repository
 |
 = note: src/gateway.js#L3-L9
 = help: the global notebook stands in no repository; keep the record here, or remove its paths first
```

```text
error[project-reference]: note.provider-status-codes refers to task.handle-timeouts-of-the-payment-provider, a record of this project
 |
 = help: move those records in the same command, or remove the references
```

```text
error[project-reference]: 1 record of this project refers to note.provider-status-codes
 |
 = note: decision.a-charge-is-never-retried mentions it in its body
 = help: move those records in the same command, or remove the references
```

### not-a-task

```text
error[not-a-task]: decision.a-charge-is-never-retried is a decision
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
error[bad-value]: tags cannot be "Provider Status"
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
error[no-path]: src/gatway.js does not exist
 |
 = help: a path is written from the root of the repository
```

### no-match

```text
error[no-match]: the pattern src/shipping/** matches no file
 |
 = help: correct the pattern; it is matched against the files git lists
```

### outside

```text
error[outside]: ../provider-notes.md is outside the repository
 |
 = help: bind a file of the repository, written from its root
```

```text
error[outside]: .agent-notebook/notes/note.provider-status-codes.md is inside .agent-notebook
 |
 = help: a record names another record in links
```

### bad-range

```text
error[bad-range]: src/gateway.js has 17 lines; the range is L16-L20
 |
 = help: bind lines the file has
```

```text
error[bad-range]: lines 10-10 of src/gateway.js are blank
 |
 = help: bind lines that hold text
```

### ambiguous-lines

```text
error[ambiguous-lines]: lines 8-9 of src/gateway.js occur 2 times in the file
 |
 = help: bind a wider range
```

### not-text

```text
error[not-text]: anb cannot bind lines of docs/provider-flow.png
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
error[ambiguous-binding]: decision.a-charge-is-never-retried has 2 failing bindings to src/gateway.js
 |
 = note: src/gateway.js#L3-L9
 = note: src/gateway.js#L11-L17
 = help: pass --replace with the lines of the one to replace
```

### no-binding

```text
error[no-binding]: decision.a-charge-is-never-retried is not bound to src/gateway.js#L11-L17
 |
 = note: src/gateway.js#L3-L9
 = help: `anb show decision.a-charge-is-never-retried` prints its bindings
```
