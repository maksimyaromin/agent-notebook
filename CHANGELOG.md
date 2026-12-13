# Changelog

## agent-notebook v2026.12.13.0.30.1

This release fixes what a repository met in its first agent sessions on 0.30.0. `anb context` answers for a directory, setup keeps a hook entry that you wrapped in a guard, and a session no longer hears about a rules link that would load nothing.

This is a patch release, package version `0.30.1` (#117). A notebook that 0.30.0 reads works the same way.

### Fixed

- **`anb context <directory>` and `anb list --path <directory>`.** A directory stands for the files under it, so both name the records bound to any of those files: a decision bound to lines of one, and a rule whose pattern matches one. Before, a directory matched only a pattern that covered the directory itself, and a decision bound to lines of a file inside it was left out, so an agent that asked about a module before planning a change got its rules and none of its decisions. A hook still brings nothing for a directory.
- **A hook entry wrapped in a shell line.** Setup takes an entry as its own when its command runs `anb hook`, alone or inside a longer line such as `if command -v anb >/dev/null 2>&1; then anb hook --agent claude-code; fi`. `anb setup` and `anb setup --check` leave such an entry as it is and report the file as unchanged, and `anb setup --remove` takes it out. Before, setup did not recognise a wrapped entry and wrote a bare one beside it.
- **The line about a missing rules link.** With `delivery.rules = "native"`, the session-start text counts a missing link only when the directory it would point at holds a rule. A clone without personal rules gets no line, and neither does a machine whose global notebook holds no rule.

### Improved

- **`anb add` without a body.** The reply to a rule or a decision written without a body says `body: empty; a decision gives its reason there`, and with `--json` every `added` reply has `empty_body`. The record is written as before. The reference skill shows `anb add` with `--body`, and says that the text of a record is changed in its file, while `--supersedes` is for a record the team replaces with another.
- **The first-touch text.** Its last line is now `Read it before you change or explain what it describes`, so it asks for the record before an answer about the code as well as before a change to it.

### Upgrade notes

1. One person installs `0.30.1`, runs `anb setup` in the repository and commits the result: setup writes the changed reference skill and raises `min-version`, and the version in the CI job where it installed one. The others run `anb update` after they pull.
2. If a settings file holds both a wrapped entry and a bare entry for the same event, `anb setup` keeps the first of them and removes the other.
3. A script that matches the last line of the first-touch text needs the new sentence.

Packages in this release: `@supolka/agent-notebook@0.30.1` and its five platform packages at the same version.

## agent-notebook v2026.12.10.0.30.0

agent-notebook keeps the rules and decisions of a repository in one notebook beside the code, for every person and every coding agent that works there. A paragraph in the agent's instructions names the steps of your work to write down, and the agent records the rules and decisions as it works; agent-notebook writes no record on its own. Each session gets the records its work needs: the current task and the rules that name no file when it starts, and the rules and decisions bound to a file the first time it works with that file. A decision about a piece of code is bound to the lines that carry it out. When someone changes that code, `anb check` fails and names the decision, and it keeps failing until someone says whether the decision still holds.

This release replaces 0.10: the file format, the commands, setup and the documentation are new. It is a pre-stable release, package version `0.30.0` (#113). It cannot share a notebook with 0.10 in either direction, so read the upgrade notes before anyone who works in the repository updates.

### New

- **`anb bind`.** It binds a record to a file, a pattern, or lines such as `src/retry.ts#L5-L11`, and writes the checksum of those lines into the record. `anb add --path` does the same for a new record.
- **`anb check`.** A changed range is `modified`, reported with the commits that touched the file, the `git diff` that shows them and the `anb bind` command that confirms the decision. It exits 1 on an error and calls no model and no network. `--fix` makes the repairs that need no judgment, and `--output-format` writes `json`, `sarif`, `github` or `gitlab` reports. When git fails in the repository, `anb check`, `anb setup` and every command that changes the project's notebook refuse with `git-failed`, quote git's error line and write nothing. `anb context` and `anb show` still answer, built from every file, with the warning `git-failed-reading`, and the session-start text tells the agent and the person. A command run with `--global` asks git nothing.
- **`anb hook` and `anb context`.** When a session starts, is cleared, compacted or resumed, the hook gives the agent the current task with its last log entry, the titles of the rules that name no file and the number of errors. The first time in a session the agent reads or changes a file, points a search tool at it or names it in a shell command, the hook gives it the rules and decisions bound to that file. A file the agent reaches another way, through a directory, a glob, a variable or a program that opens files itself, brings nothing at that moment. `anb context` prints the session-start text in a terminal, and `anb context <path>` the text of a file. Past `delivery.deadline-ms`, 1,000 ms by default, the hook prints nothing and the session goes on; on a notebook of thousands of records it answers in a fraction of a second ([Measurements](https://agent-notebook.supolka.dev/sources/measurements/#how-long-a-check-a-context-and-a-hook-take)).
- **`anb setup`.** It finds Claude Code, Codex, Pi, an agent that reads `AGENTS.md`, GitHub Actions and GitLab CI, and writes the hooks, the reference skill, a block in `CLAUDE.md` or `AGENTS.md` and a CI job that runs `anb check` with the version that wrote it. Any other coding agent gets the notebook from that block or from one hook entry written by hand. `--git-hook` adds the check before a push, `--check` lists what differs, and `--remove` takes out what setup installed and keeps the records.
- **`anb start`.** On any branch but the repository's default one, it writes the checked-out branch into the task, so a clone of that branch opens on the task. `anb log` appends to the task's log, and `anb close --outcome` ends it and moves it to the archive.
- **`config.toml`.** The notebook's settings say what reaches a session and when. A notebook declares fields of its own there, which `anb add --field` sets and `anb list --field` selects by.
- **`local/` and `~/.agent-notebook/`.** `--local` keeps a record in one clone and `--global` in the global notebook for every project on the machine; a session lists the rules of both under a heading of their own, after the repository's. `anb move` moves records between the three.
- **`min-version` and `anb update`.** An `anb` older than the notebook's `min-version` reads it, refuses every write with `version-too-old` and names the version to install. `anb update` installs it with the package manager that installed `anb`, after asking at a terminal.

### Improved

- **Linux binaries.** They are linked statically against musl, so one binary runs on glibc and musl systems. Before a release is published, each one runs in a Debian 12 container and an Alpine container.

### Upgrade notes

1. This version and 0.10 cannot share a notebook, so everyone moves at the commit that migrates it. On a format 1 notebook this version refuses every command that reads or writes records with `older-format`, except `anb migrate`. The hook entries 0.10 installed stay until `anb migrate` rewrites them. Until then this version answers them at session start with a short text for the agent and a line for the person, both naming `anb migrate`, and at every other event with nothing. 0.10.1 refuses every command on a format 2 notebook with `newer-format` and writes nothing. Its hook accepts the entries this version writes: at session start it tells the agent that `anb` needs an update, and at other events it prints nothing and exits 0. Anyone who stays on 0.10 until the migration commit should be on 0.10.1 by then. 0.10.0 does neither. It does not refuse a format 2 notebook. It does not read `config.toml`, so `min-version` does not stop it. The hook entries this version writes fail under it, and its sessions receive nothing. Its `anb add` writes a format 1 file that `anb check` then reports as `missing-field`. [Versions](https://agent-notebook.supolka.dev/documentation/versions/#notebooks-written-by-010) has both sides.
2. One person installs this version first. Neither 0.10.0 nor 0.10.1 has `anb update`, so this once the install is by hand: `npm install -g @supolka/agent-notebook@0.30.0`, or the same package with the package manager that installed 0.10. A global install changes the `anb` of every repository on that machine, so each other repository still in format 1 gets the same refusals and the same session-start text until it is migrated too.
3. On a branch with every change committed, `anb migrate --dry-run` prints every move, every field change and every installed file the migration rewrites, and writes nothing. `anb migrate` then rewrites the notebook, and `anb check` confirms it. Commit the result as one commit. `anb migrate` refuses with `no-repository` when the project has no `.git`, and with `git-failed`, quoting git's error line, when git cannot be started or refuses the repository; `git status` has to succeed before the migration runs. Before it writes anything, the run and the dry run alike refuse an installed part they cannot read as agent-notebook's, such as a hook file that is not valid JSON (`not-managed`), so a refused migration leaves nothing half migrated. It also refuses with `uncommitted-changes` when anything it would change has uncommitted changes, untracked files included: the notebook, the instruction files, the hook files and the skills. So `git restore` and `git clean` undo the whole migration inside the repository; the personal records it moves out of your home directory are the exception (step 5). A run that stopped half way finishes when it runs again. A migration that 0.10's own `anb migrate` began and did not finish is refused with `unfinished-migration` until 0.10 finishes it.
4. In the records, every 0.10 id stays the record's name. A closed or cancelled task, a closed question and a superseded or retired record move to `archive/`. A decision of kind `rule` moves to `rules/` under its old name, the kind `shape` is dropped, and any other kind becomes a tag. A question becomes a note tagged `question`. `by`, `via` and `taken-by` become `author`, `agent` and `assignee`. A code link of a decision or a note becomes a binding to that file, with no checksum until `anb bind` names lines. `priority`, `blocked-by`, `to`, `hold`, `review-by` and every other field format 2 does not build in keep their names and values and are declared in `config.toml`.
5. Around the records, the migration writes `config.toml` with `format = 2`, its own version as `min-version` and the field declarations, and leaves 0.10's `config` as the one line `format: 2`. It removes 0.10's lock, sessions and migration journals and its lines in `.gitignore`. It moves the personal records 0.10 kept for this project in your home directory to `.agent-notebook/local/`, which git ignores, so git does not move them back. It rewrites the hook entries, the skill and the instruction block that 0.10's setup installed, as `anb setup` writes them for the same agents, and removes 0.10's line from `AGENTS.md` and `CLAUDE.md`, `.anb-setup.json` and the `anb-atlas` skill. It writes no CI job: `anb setup --ci github` or `--ci gitlab` adds one, and `anb setup --agent pi` adds Pi.
6. When the migration merges, everyone else installs `0.30.0` the same way. Codex runs a project's hook entries only after a person has reviewed them, and Pi runs the project's extension only after the project is trusted. A record written by 0.10.0 after the merge fails `anb check` with `missing-field`; 0.10.1 refuses to write one. For later releases, one person installs the new version, runs `anb setup`, which raises `min-version` and the version in the CI job, and commits; the others run `anb update` after they pull ([Bring your team along](https://agent-notebook.supolka.dev/daily-work/bring-your-team-along/#which-anb-each-person-runs)).
7. The global notebook in your home directory migrates on its own: `anb migrate --global --dry-run`, then `anb migrate --global`, which first copies `~/.agent-notebook` to `~/.agent-notebook.format-1` and refuses with `copy-exists` when that copy is already there. Until then, commands with `--global` refuse with `older-format`, and the session-start text names the global notebook as format 1 and lists none of its rules. Once it is migrated, 0.10.1 refuses the global notebook with `newer-format`, and 0.10.0 does not. Migration does not rewrite a hook entry for 0.10's `anb hook` that lives outside the repository, such as one in your own agent settings. While the project's notebook is format 1, that entry gives the same session-start lines as the project's own entries. Once the notebook is format 2, and in any repository with no notebook, it exits 1 without blocking the session and prints a line saying that `anb setup` rewrites the entries in the repository's hook files and that an entry in any other file is removed by hand.
8. Scripts that parse replies need rewriting. TOON is gone: without `--json` a command prints text for a person. With `--json` it prints JSON, one value per line, and none of 0.10's reply shapes carries over. Exit code 0 means done, 1 means `check` found an error or a `--check` found a file that differs, and 2 means a refusal. `anb hook` exits 1 on arguments it cannot parse and on an earlier release's hook command outside a format 1 notebook, and neither blocks the session. [JSON output](https://agent-notebook.supolka.dev/documentation/json-output/#what-each-command-prints) gives every shape.
9. These 0.10 commands and options are gone or renamed:
   - **`recall`** is gone. `anb context` prints the text a session starts with, `anb list <text>` searches names and titles, and `anb show <name>` prints one record with its bindings and the records that name it.
   - **`status`, `ready` and `debt`** are gone. `anb list tasks` lists the open tasks and narrows them with `--assignee` or `--field`, and `anb check` reports what is broken. Nothing works out which task is ready to start.
   - **`edit`** is gone. A record is edited in its file with any editor, `anb bind` changes its bindings, and `anb check` reports anything the edit broke.
   - **`comment`, `retire` and `reopen`** become `anb log`, `anb archive` and `anb restore`. A record that replaces another is written with `anb add --supersedes`, which archives the old one.
   - **`close --body` and `close --reason`** become `close --outcome`, which says whether the task was done, dropped or replaced, and why.
   - **`submit`, `hold`, `unhold`, `block` and `unblock`** are gone, and no command replaces them. The fields they wrote stay as declared fields.
   - **`start --next` and `start --join`** are gone, and so are session claims. The current task is the one `anb start` set in this session or this working tree, or the open task whose `branch` names the checked-out branch.
   - **`delete`, `import`, `graph` and the `anb-atlas` skill** are gone, and nothing replaces them.
   - **`--personal`** becomes `--local`, and the records live in `.agent-notebook/local/` of the clone.
   - **`.agents/anb.md`** is no longer read by anything `anb setup` installs. Setup leaves the file where it is.

Packages in this release: `@supolka/agent-notebook@0.30.0` and its five platform packages at the same version.

## agent-notebook v2026.12.09.0.10.1

A later version of agent-notebook writes notebooks in a format that 0.10 cannot read. In such a notebook, 0.10.1 refuses to write and says at session start that anb needs an update. Before this release, 0.10 failed on records it could not parse, and its session hook failed at every session.

This is a patch release, package version 0.10.1. A notebook that 0.10.0 reads works the same way.

### Fixed

- Every command refuses a notebook in a newer format with `newer-format` and writes nothing. A notebook is in a newer format when its config names a format above 1 or when it holds `config.toml`. The refusal comes before the command takes its lock. It covers the project notebook, the personal store and the global notebook that the command opens. A read reports that one fact instead of parse errors. At session start the hook gives the agent the fact and asks it to tell the developer that anb needs an update before it works with the notebook.
- `anb hook` accepts `--agent <name>`, the form of the hook entries that the later version writes into a repository's agent settings. 0.10.0 refused that argument and exited 1, so in Claude Code a teammate's session showed a failed hook at its start and after every Read, Edit and Write. With `--agent claude-code` or `--agent codex`, the hook prints the session-start text of `anb hook` on `SessionStart` and nothing on any other event. With `--agent pi`, it prints `{"text": ...}` with the same text on `session_start` and `{}` on any other event. With an unknown agent it prints nothing. It always exits 0.

### Upgrade notes

- If a teammate will migrate your repository to the new format, install 0.10.1 before their migration commit arrives. 0.10.0 does not refuse the new notebook and does not accept its hook entries.

## agent-notebook v2026.09.30.0.10.0

Knowledge that serves one piece of work can now leave with it. Bind a design's Decisions, specs and Questions to its Task, and they move to the archive when the Task does, while the Tasks that cite them still reach them. A session opens on its work and the rules that bind it, and one command reads everything a record connects to.

This is a pre-stable minor release, package version 0.10.0, with interface changes. Read the upgrade notes before updating scripts that parse replies or call `recall --for`.

### New

- **Records bound to a Task.** `add --task` and `edit --task` bind a Decision, Note or Question to the Task it serves, and `edit --clear task` removes the binding. Archiving the Task takes its bound records along in their current state and lists them as `bound`. An open bound Question refuses the archive. Restoring the Task brings back the records that still bind, and a record restored on its own returns unbound. A `rule` is never bound. (#96)
- **The close reply names what would outlive the work.** Closing a Task lists, as `unbound`, the Decisions, Notes and Questions born from it that no binding covers, each with the command that binds it. (#96)
- **`show` reads every relation.** It lists every record the named one relates to directly, as ids grouped by relation in both directions, archived records included and never cut. `start` replies with the same read under `record`. (#96)
- **`edit --kind`.** A Decision's or Note's kind can be corrected in place. A bound record becomes a rule only when the same edit clears its task. (#96)
- **`check` finds references the tool cannot read.** A `[[slug]]` in a body whose slug names a record is reported as `unreadable-reference`, with the full id to write. A record left in the working set by its archived Task is reported as `broken-binding`. (#96)

### Improved

- **A session opens with work and rules.** A bare `recall` and the session hook carry the work, the session's focus as its id and title, and every live `rule` and `drift` Decision from the project, personal and global notebooks. Each source counts the Decisions and Notes it left out and gives the command that lists them. Under the budget, rule bodies are shortened and then dropped before any work or rule row. (#91, #96)
- **Search matches words from their start.** `list --match` and `recall "<phrase>"` share one match: every word of the phrase must start a word in the record, so `lock` finds `locking` but not `blocked-by`. A recall phrase is a search that lists every match. (#96)
- **Readable ids.** `add` derives the id from the title, cut at a word boundary within 64 characters, and names the record that already held a taken id as `collision`. Ids may take 96 bytes. A title with no ASCII letter or digit is refused until an id is chosen with `--id`. (#92, #96)
- **The skill teaches when to bind and how to cite.** It adds a table of the reads that answer a question, the rule to cite a governing Decision by its full id, and when a record should leave with its Task. The worked session runs a design Task end to end. (#96)

### Upgrade notes

- `recall --for <id>` is removed. Use `anb show <id>` to read a record with everything it relates to; `start` already replies with that read.
- A bare `recall` and the hook no longer carry `shape` Decisions or Notes. Record a practice every session should see as a `rule` Decision, correcting an existing one with `edit --kind rule`. The reply's `focus` is now `{id, title, read}`, memories no longer carry `related`, and each source may carry `other` and `more`. A recall phrase returns no `work` or `focus`.
- `show` and the `record` block of `start` print relations as plain id arrays named `from`, `born`, `task`, `bound`, `blocked-by`, `blocks`, `links`, `linked-by`, `mentions` and `mentioned-by`. The previous `{count, omitted, rows}` sections for mentions and incoming links are gone.
- `add` without `--id` no longer creates a random id. Scripts that create a record and name it in a later command should pass `--id`. Existing ids remain valid.
- The graph document is contract version 5 and draws a `bound` edge. `bound` joins `waits`, `born` and `mentions` as a word a link kind cannot use.
- Older binaries report an id longer than 64 bytes as `bad-id` and treat a `task` field as unknown. Update every agent that writes to a notebook before using longer ids or bindings in it.

## agent-notebook v2026.09.12.0.9.0

Project knowledge, personal practices and unfinished work now meet in one working-memory workflow. A conversation can resume its own Task while other conversations and colleagues work independently. Records remain plain Markdown, and a small piece of work needs only a clear outcome, not a separate report or a prescribed planning ceremony.

This is a pre-stable minor release with interface changes. Read the upgrade notes before updating scripts or installed agent integrations.

### New

- **Recall across three audiences.** `anb recall` combines current work, shared project knowledge and private practices, labelling their sources. Search by phrase or use `--for <id>` to prioritize a subject's context. Shared knowledge remains available regardless of its author; bounded replies disclose omitted content and provide follow-up reads.
- **Independent conversation focus.** `anb start` resumes the current session's Task. `start --next` selects and claims eligible work under one lock, preferring your assignments before the untaken queue. Session identity stays local and separate from human ownership. Deliberate collaboration between local sessions uses `--join`.
- **Project-specific personal practices.** `--personal` stores knowledge for this person in this project, outside the repository. `--global` remains the home for practices across projects. Recall discovers both without requiring the agent to locate their directories.
- **Import and migration.** `import` adds an existing record tree while preserving source ids, dates and bodies. `migrate` normalizes envelopes to YAML and retains recoverable originals. Both provide a read-only `--check` preview.
- **Date-and-version release names.** New tags use `vYYYY.MM.DD.MAJOR.MINOR.PATCH`; the final components must match the package version. Published release names are unchanged.

### Improved

- **One reply document.** Default output uses standard TOON through a pinned codec. `--json` encodes the same fields and selected content. Counts, omissions and recovery commands are structured, and the budget applies to the encoded reply.
- **A shorter completion workflow.** Record a Task's outcome with `close --body` or `--body-file`. Create a separate Note only when the finding deserves its own lifetime. Archiving a Task no longer archives related knowledge.
- **Intent-oriented instructions.** The supplied skill teaches selective capture, consolidation, shared domain language and named-work discovery. It distinguishes responsibility for a result from assignment of its individual parts and explains when coordination is needed.
- **Project customization without a skill fork.** Put workflow extensions in `.agents/anb.md`. Setup preserves that file and project-owned instructions while updating managed skills and supported startup hooks. Its discovery paragraph also explains how to read the Markdown without the CLI.
- **Consistent text inputs.** Creation, editing, comments and outcomes accept the corresponding `--body` and `--body-file` inputs, including standard input and multiline text. The documentation, help and generated examples follow the revised workflow.

### Fixed

- **Consistent work selection.** Recall, its startup hook and other work views honor the same configured `scope`. Subject membership follows origin descendants; external prerequisites affect readiness without becoming part of the selected work.
- **Completion respects prerequisites.** Successful closing refuses unfinished dependencies and names what to inspect. Cancellation remains explicit and does not cancel related work. Repeating a completed transition preserves the recorded outcome.
- **Safe continuation and recovery.** Local claims, locks and interrupted starts preserve session focus and record changes together. Archive and restore refuse divergent copies instead of discarding one. New random ids avoid dependence on a shared sequential allocator.
- **Review handoffs stay current.** Resuming or reopening a Task clears the previous review recipient so a later review does not silently return to the wrong person.

### Upgrade notes

- Replace `close --note`, `--pr`, `--sha`, `--report` and `--no-proof` with a concise outcome through `--body` or `--body-file`. Cite a pull request or commit in that outcome. `--reason` still ends work without completing it; existing report Notes remain readable.
- Rerun `anb setup --agent <host>` to refresh managed instructions and hooks. Custom integrations using `status --hook` must move to the installed `anb hook` adapter; ordinary session reads use `anb recall`.
- Update consumers of the previous custom text layout or JSON reply shapes. TOON and JSON now share one structured contract; use the reply reference and generated examples when adapting a parser.
- Generated ids are no longer derived from titles. Use the id returned by `add`, or supply `--id` explicitly when a readable fixed id is needed. Existing ids remain unchanged.
- For a work group, ensure its actual children carry `from: <hub>`. `--for` no longer treats dependency or contextual links as membership. Older dependency-only plans need explicit origins on their constituent work, not on external prerequisites.
- Preview envelope normalization with `anb migrate --check`. Review older values that used surrounding quotes literally before applying migration. Reads do not migrate records automatically.
- Knowledge lifetime is independent of Task archival. The former semantic-conflict and private-shadow heuristics have been removed; agents assess conflicting claims from their evidence and scope.

Packages in this release: `@supolka/agent-notebook@0.9.0` and its five platform packages at the same version.

## agent-notebook v2026.09.08.4

A narrowed listing says whose it is. Under `scope: mine` an agent that never typed a flag read `count: 0` as an empty epic or an empty notebook; now every read narrowed to one identity says so and names the call that widens it, as Status did. The packages move to 0.8.0: a line joins three replies and a field joins two JSON documents, which by the versioning rule this release also writes down is a minor.

### New

- **`by:` on `list`, `ready` and `graph`.** A read narrowed to one identity, by a flag or by the `scope` key, opens with `by: <name> — anb <verb> … --team`, the other narrowings of the call carried into the widening command; JSON `list` and `ready` carry `by` beside `count`. Everyone's read, `--team` and `--untaken` print nothing. (#83)
- **Whose question, which flag.** The skill's Orient section carries a table: what is mine, what a colleague is doing, where the epic or the team stands, what can be taken, and why a held Task is not in the queue, each with its read and its reason. (#83)

### Improved

- **Releases move by semantic versioning.** The releasing guide states which number a release moves: patch for a fix that changes no documented shape, minor for anything added, major for a removal, a rename or a changed meaning, and only the maintainer moves the major. (#83)

Packages in this release: `@supolka/agent-notebook@0.8.0` and its five platform packages at the same version.

## agent-notebook v2026.09.08.3

A link is an edge, and a record names whom it waits on. A schema Note could not enumerate the documents that declared it theirs, and under `scope: mine` the person a Question or a review waited on never saw it; this release closes both, under one ruling: the notebook is working memory an agent reads, not a channel, so each relation is one line in the skill and nothing more. The packages move to 0.7.0: the graph document is at version 4, the review section of Status is a table and the questions table gains a column, so a script built on any of those reads the entries below first.

### New

- **A link to a record id is an edge.** A `link` line whose target is a record id relates the two records under the link's kind, out of the record carrying the line into the record it names. `show` lists the carriers as `linked-by[N]: <id> (<kind>), …` and `--json` as `linked-by: {count, rows: [{id, kind}]}`; `graph` draws the edge under the link's own word, so a schema and its documents, or a rule and the drift that departs from it, are one picture; `list --for <id>`, `graph --for <id>` and `--focus` reach what links a record, as far as the links go. A link kind may be any word but `waits`, `born` and `mentions`, which the graph draws itself, and a record cannot link itself. The graph document is at `v` 4. (#80)
- **A record names whom it waits on.** A `to` field on a Task or a Question, written by `add --to <name>`, `submit --to <name>` and `edit --to <name>`, erased by `edit --clear to`. The record waits on that person only while it waits at all, an open Question or a Task in review, so a Task taken back and submitted again waits on the same reviewer, and `add task --to` names the reviewer ahead of the first submit. `list --to <name>` narrows any listing by addressee and composes with every other flag. (#80)

### Improved

- **A narrowed Status shows what waits on you.** `--mine`, `--by <name>` and `scope: mine` answer with what a person holds, wrote or is waited on for, so a reviewer with nothing of their own still opens on the review that waits on them. The review section is `review[N]{id,taken-by,to}`, a table like `held`; the questions table is `questions[N]{id,age,by,to,title}`; a `list`, `ready` or Status row carries `to` in `--json` beside `by` and `taken-by`. (#80)
- **The skill mentions the relations.** One sentence each: a `--link "<kind> <id>"` declares a relation of your own and the tool walks it back, and a Question put to a person or a review handed to one waits on them. The worked session puts a doubt to a colleague, hands the review over and opens the colleague's narrowed Status on both. (#80)

Packages in this release: `@supolka/agent-notebook@0.7.0` and its five platform packages at the same version.

## agent-notebook v2026.09.08.2

A Task belongs to who holds it. A team in which one person plans and the others do asked for reads that answer with the work each person holds, not with what each person wrote; this release is that ruling and the reads a planner and a developer need beside it. The packages move to 0.6.0: `--mine`, `--by <name>` and `scope: mine` no longer admit a Task by its author, and Status and a listing's JSON filter gain a field, so a script built on either reads the entries below first.

### New

- **Handing over at creation.** `add task --taken-by <name>` writes a Task and hands it over in one command, guarded like `edit --taken-by`; `add task --mine` takes it for the identity, and is refused with the fix named when the host knows nobody. A planner's session is one line per Task. (#76)
- **The pool is one read.** `--untaken` on `ready`, `list` and `graph` is the Tasks nobody holds, the ones anyone may take. It answers whose outright, so it outranks `scope: mine` and is refused beside `--by`, `--mine` or `--team`; the truncation hint carries it, and a listing's JSON filter carries `untaken`. (#76)
- **A narrowed Status counts the pool.** Under `scope: mine` a developer who held nothing saw a quiet notebook while the pool had work. The dashboard now prints `untaken: N — anb ready --untaken` when it is narrowed and the pool is not empty, a pool alone opens the gate, and `--json` carries `untaken.count`. The team's dashboard lists the pool in its queue and carries no count. (#76)

### Improved

- **Mine is what I hold.** `taken-by` names a Task's holder and `by` its author, and for a Task `mine` is `taken-by` and nothing else; `by` keeps meaning `mine` for a Question, a Note or a Decision. A Task you wrote and handed to a colleague is the colleague's in every read, and a Task nobody holds is nobody's, however many people wrote or planned it. `--by <name>` answers with a colleague's work the same way, and the dashboard's own-first order and marks read the holder. (#76)
- **The skill takes from the pool.** A session resumes the active Task, else takes the top of the user's queue, else the top of `ready --untaken`; the team paragraph is written around holder and author, and the worked session shows a hand-over at creation, the pool and a narrowed Status with an empty queue. (#76)

Packages in this release: `@supolka/agent-notebook@0.6.0` and its five platform packages at the same version.

## agent-notebook v2026.09.08.1

Status is where the work continues, and every listing narrows the same way. A team on one notebook asked for a read side that answers each of its questions once, and for a complexity revision before another flag was added; the revision is this release. The packages move to 0.5.0: `search` and `overview` are gone, `graph --ready` with them, Status no longer prints rules, epics or Debt rows, and the graph document is at version 3, so a script built on any of those reads the entries below first.

### New

- **One narrowing for every read.** `list`, `ready` and `graph` take `--for <hub>`, `--tag`, `--match <text>`, `--by <name>`, `--mine` and `--team`; `list` and `graph` also take `--type`, `--kind` and `--archive`. Each flag is a predicate over the same notebook, two flags ask for the intersection, and a narrowing changes what is shown, never what is true: a Task waiting on a colleague's stays blocked when their work is left out. A kind no type allows, a malformed tag or an empty text is refused with the vocabulary named, and a truncation hint carries every flag it was asked with. `anb <verb> --help` and the commands reference document the flags once. (#72)
- **The notebook says whose records a read answers with.** The config key `scope` is `team` by default; `scope: mine` narrows every read, Status and the session hook included, to the records the identity created or took, and `--team` widens one call. `--mine` and `scope: mine` without an identity are refused with the fix named. (#72)
- **The open Questions open the session.** Status carries a `questions[N]{id,age,by,title}` section, the reader's own first and then the oldest first, so a session sees the doubt it is about to work past. (#72)
- **`anb debt`.** Every sign of decay on its own line, in the clock table's order, bounded like every listing, with the same rows as `{count, debt}` in `--json`. (#72)

### Improved

- **Status is the work.** Active Tasks with the first one's last log line, review, held, the ready queue, the open Questions, and `debt: N — anb debt`. Rules and epics have no section and knowledge never opens the gate: a notebook of rules alone is quiet, and a rule is read before the work it binds with `list --type decision --kind rule`. Review and held lead with the reader's own and name another person's, and held carries a `taken-by` column. Under a narrowing a `by: <name> — anb status --team` line says so, and every hint on the dashboard carries the same `--by`. (#72)
- **`search` is `list --match`.** A text is one more predicate over id, title, tags, people and body, composable with every other flag; `--archive` reaches history, which `search` read by default. `overview` is `list --all`, and a type of it `list --type <t>`. (#72)
- **The graph is `list` with edges.** `graph` takes the listing's flags and no `--ready`: a ready Task waits on nothing live, so a graph of ready Tasks alone had no edges to draw, and every node still carries `ready` for a page to key on. The document's `slice` names each narrowing under its flag, and `v` is 3. (#72)
- **The dashboard opens nothing in the archive.** Epic progress is a read of its own: `ready --for <hub>` is an epic's queue, `list --for <hub> --archive` its whole membership, and a hub's graph node carries `closed/total` and `next`. (#72)

Packages in this release: `@supolka/agent-notebook@0.5.0` and its five platform packages at the same version.

## agent-notebook v2026.09.08

The notebook knows who is asking. Two issues from a team sharing one notebook close here: `by` was written and never read back, and a notebook of rules with no Task started every session blind to them. The packages move to 0.4.0: the ready table gains a column and a log entry is signed `by/via`, so a script that parsed either by position reads the header first.

### New

- **A Task is taken, never assigned.** `start` records who took the Task as `taken-by` and refuses a Task someone else took, a replay by another identity included, with the new `taken` refusal; `edit --taken-by` hands it over and `edit --clear taken-by` erases it. Nobody assigns work: `add` has no way to take a Task for someone else. (#67)
- **Your own records, and a colleague's.** `ready` and `list` take `--mine` and `--by <name>`, composable with `--for`, keeping the records an identity created or took; the ready table names who took each Task in a `taken-by` column, and `search` matches `by`, `via` and `taken-by`. (#67)
- **The identity the host acts under.** `ANB_BY` names it outright, for a checkout with no git identity or one whose git name is not the notebook's; otherwise git's `user.name` answers. `add` signs `by` with it, and `--mine` without one is refused with the fix named. (#67)

### Improved

- **Status opens on your work.** The caller's active Tasks lead the dashboard, and a Task another person took carries their name after its title; the hook gets the same. Every other section stays the whole project's. (#67)
- **A log entry names the person and the hand.** `comment` signs `by/via`, the form a cited record is attributed in, so the human stays in the trail beside the tool. (#67)
- **Rows carry their people.** `list`, `ready` and `search` rows, and Status `active` rows, carry `by` and `taken-by` in `--json` when the record has them. (#67)

### Fixed

- **A standing rule opens Status.** A notebook holding rule Decisions and no Task printed the quiet line, so the session hook delivered nothing of the law until the first Task existed; a live rule now counts as signal, and a shape Decision or a Note alone still leaves the notebook quiet. (#67)

Packages in this release: `@supolka/agent-notebook@0.4.0` and its five platform packages at the same version.

## agent-notebook v2026.09.06.2

The third release of the day, and the first shaped by an adopter: seven issues were filed after the tool was set up on an existing project and its history replayed through the live verbs, and six of them close here. The packages move to 0.3.0: `anb setup` now refuses to wire an agent nobody named, so a script that ran it bare must name one.

### New

- **Setup wires only the agents named.** `anb setup --agent claude-code`, `--agent codex`, or `--agent agents-md` for any tool that follows the agents.md convention, repeatable; without the flag setup refuses and names the three. `--remove` takes the same flag, a file two agents read goes only when every reader is named, and a host directory setup emptied goes with its files. (#54)
- **A body from a file or a pipe.** `add` and `edit` take `--body-file <path>` beside `--body`, with `-` for standard input, and `close --note -` reads standard input by the same rule. (#52)
- **A link declared after the fact.** `edit --link` and `edit --unlink` splice links like tags, and a link naming a record must name one that exists. A Decision that cites another as context declares the relationship once, and `may-conflict` then names only the pair nobody has judged. (#53)
- **Debt as data.** Each row of `status --json` carries its signal's fields beside the printed line: the id and days of a clock, the pair of a `may-conflict`, the file and error count of an invalid record. (#50)

### Improved

- **A report's id is its Task's.** `close --note` mints `note.report-<task slug>`, guessable from the Task and never cut on a stopword; existing reports keep their ids. (#51)

### Fixed

- **The setup snippet is a paragraph of its own.** A guide ending with a list item no longer reads the snippet as part of that item, and removal leaves a guide ending on one newline as it was. (#49)

Packages in this release: `@supolka/agent-notebook@0.3.0` and its five platform packages at the same version.

## agent-notebook v2026.09.06.1

The second release of the day, and the first named by the same-day counter. Notes take three new kinds, the skills teach the author's own method from an idea to its proof, and the documentation and the README present the product in that voice. The packages move to 0.2.0: an older binary refuses the new Note kinds.

### New

- **Three kinds of Note for shaping work.** `idea` keeps a request with its source, its constraints and where the agreement stands; `model` holds a piece of the domain as the project understands it; `spec` states what a change is expected to do. They join `fact`, `term` and `guide`, and none of them turns knowledge into a Task. (#39)
- **The author method in the skill.** The `anb` skill starts a change from an idea Note, lets Tasks emerge `--from` it, keeps one Task active, cites what a record rests on and closes with evidence. The atlas skill applies the same method before it acts on review comments and tells a record's type from its kind. (#39)
- **The Ideas and Domain guides.** Two pages in the documentation on capturing a request and keeping a domain model, beside the guides on the session, Tasks and knowledge. (#39)
- **The project's mark.** The lockup at the top of the README, the mark beside the site title, the favicons and a brand directory with every variant. (#34, #38)

### Improved

- **Documentation in the author's voice.** The README and the landing page present the product, the contribution guide addresses developers who know their craft, and the release guide follows the workflow as it runs, with recovery when publication only partly succeeds. (#39)
- **A release tag is its day.** The first release of a day is `vYYYY.MM.DD`; each further release that day appends `.N`, counting from 1. The Release workflow refuses a tag of another shape before it creates a release or publishes a package. (#40)
- **The documentation build warns about nothing.** A declared translations collection, a 404 page of the site's own, and a chunk limit set just above the diagram grammar. (#36)

Packages in this release: `@supolka/agent-notebook@0.2.0` and its five platform packages at the same version.

## agent-notebook v2026.09.06

The first release published entirely by the repository: a tag builds every platform, creates the GitHub release and publishes the packages through npm's trusted publishing, with no token anywhere. Nothing changes for a user of `anb`; the packages move to 0.1.1 so the chain has something to publish.

### Improved

- **The skill module is two symmetric children.** `skill` owns what the installed skills share: the frontmatter mark, the list of installables, writing a skill's files and diffing them. `skill/anb` renders the `anb` skill from the binary and `skill/atlas` carries the hand-written atlas skill, one file per skill.

Packages in this release: `@supolka/agent-notebook@0.1.1` and its five platform packages at the same version.

## agent-notebook v2026.09.05

The first release. A project's working memory as typed records in plain markdown files, and one command, `anb`, that any coding agent runs to read and write them. Four kinds of record with lifecycles the tool enforces, a Status that fits a token budget, a check that names the repair for anything it finds, and a skill rendered from the binary so what agents learn cannot drift from what the tool does. Installs from npm with a native binary per platform, or with `cargo install`.

### New

- **Four kinds of record, one file each.** Tasks, Decisions, Notes and Questions live under `.agent-notebook/`: a fenced envelope of `key: value` lines the tool owns, then a body it never parses. A state moves only by command, no move deletes a file or frees an id, and the archive keeps every settled record together with its reports.
- **The verbs of a session.** `add`, `start`, `submit`, `close` with a proof or a reason, `reopen`, `hold` and `unhold` with the reason on record, `block` and `unblock` with a cycle refused the moment it is written, `comment` as the Task's log, `retire` for a Decision or Note without a successor. A Question closes into the record that settled it. (#7)
- **`ready` is the dispatch queue.** Open, unblocked, unheld Tasks, most urgent first, and `--for <hub>` narrows it to one epic. An epic is a hub Task: children are born `--from` it, and the hub waits on them until the last one closes.
- **Status within a token budget.** A session opens on the active Task with its last log line, the standing rules, what waits on hold and the debt the notebook owes. The composite degrades in a fixed order to stay under the budget, 1500 tokens by default, and a held Task waits in its own section instead of posing as the active one. (#9)
- **One reply shape for every command.** An `ok:` line with the verb, the id and what changed, or a refusal with its code, the fact and a command that runs as printed. Tables name their columns once, listings are bounded and `--all` lifts the bound, `--json` returns the same data everywhere, and a repeated command answers `(already)`. The vocabulary is one plain word per concept, judged term by term. (#7, #14, #23)
- **`check` names the repair.** It reads every file, names each line it cannot accept and the command that fixes it, so a hand edit or a bad merge never silently drops a record. `edit --clear` erases a field, `restore` brings an archived record back byte for byte, and `delete` removes a record born by mistake but refuses while anything cites it. (#4)
- **Two agents at once.** Writers and readers serialize on a lock at the notebook root, so nobody reads a cascade half finished.
- **`setup` wires the agents.** One line in `AGENTS.md` and `CLAUDE.md` between markers, a `SessionStart` hook for Claude Code and Codex that runs `anb status --hook`, and the skills where each agent looks for them. Running it again patches in place, and `--remove` takes out only what setup wrote. (#10)
- **A skill rendered from the binary.** `anb skill` prints the `anb` skill from the same definitions that print `--help`, with every example run on a scratch notebook, and CI diffs the committed copy against the rendering. Its references live under `references/`, and its common mistakes are the ones the tool makes easy. (#11, #12, #22)
- **The atlas skill.** `anb graph --json` prints the notebook as records and edges, and `anb-atlas` teaches an agent to draw it as one self-contained page: a legend that filters, a side panel for the record, and comments that come back as lines the agent turns into commands. (#13, #22)
- **Your own notebook.** `--global` names a notebook in the home directory for Decisions and Notes that outlive one repository; Tasks and Questions are refused there. The write paths and `check` read it too. (#8)
- **Installs from npm or cargo.** `@supolka/agent-notebook` carries the launcher and one package per platform, macOS and Linux on x64 and arm64 and Windows on x64, with no postinstall download; `cargo install` builds from the repository. A tag builds every platform and publishes a GitHub release with the archives and their checksums. (#17, #18, #27)
- **Documentation.** A site at agent-notebook.supolka.dev, with the command and refusal reference pages rendered from the binary and checked in CI, and a README with one default adoption path. (#15, #16, #20, #21, #26)

Packages in this release: `@supolka/agent-notebook@0.1.0` and its five platform packages at the same version.
