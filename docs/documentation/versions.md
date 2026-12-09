---
title: Versions
description: 'Which version of anb may write a notebook, what an older one does with it, how anb update installs the version the notebook requires, and how anb migrate rewrites a notebook written by 0.10.'
---

Every clone writes the same notebook, so `min-version` in `config.toml` names the oldest `anb` that may write it. That version and every newer one write the notebook. An older one still reads it, refuses every command that would change it, and tells you and your agent which version to install. `anb update` installs that version the way your `anb` was installed, once you agree. A notebook written by `anb` 0.10 is in format 1, and `anb migrate` rewrites it as one change in git that you can review and undo.

## Which `anb` may write a notebook

`anb setup` and `anb migrate` write their own version into `min-version` when the line is missing or names an older version. Setup's reply says when it raises the line: `min-version = "<new>", was "<old>": an older anb reads this notebook and does not write it`. No other command touches it. To roll out a version, or to take one back, a person edits the line and commits it with the rest of the change; [Bring your team along](../daily-work/bring-your-team-along.md#which-anb-each-person-runs) gives the order of a rollout. Without the line, a notebook requires no version. [Settings](settings.md#every-setting) defines the key and the files that may set it.

Two other things decide which `anb` runs. The CI job that setup writes runs it through npx as `@supolka/agent-notebook@<version>`, where `<version>` is the version of the `anb` that ran setup. A later `anb setup` by a newer `anb` rewrites that line, and until it does, `anb setup --check` reports the job file as differing ([Setup](setup.md#check-an-installed-setup)). The hooks run `anb` by name, so a session gets whichever `anb` comes first on the `PATH` of the person who started it.

## What an older `anb` does

Here `config.toml` requires the next patch release, and the `anb` that runs is one release older:

<!-- fixture: webhook-delivery -->
<!-- run: perl -i -pe 'BEGIN { ($v) = qx(anb --version) =~ /(\d+\.\d+\.\d+)/; @n = split /\./, $v; $n[2]++; $v = join ".", @n } $_ = "" if /^min-version/; $_ .= qq(min-version = "$v"\n) if /^format = /' .agent-notebook/config.toml -->

<!-- output -->
```text
$ cat .agent-notebook/config.toml
format = 2
min-version = "0.30.1"
$ anb add note "Attempts are numbered from one"
error[version-too-old]: this notebook requires anb 0.30.1 or newer; running anb 0.30.0
--> .agent-notebook/config.toml:2
 = help: install `@supolka/agent-notebook@0.30.1` with your package manager
$ anb list decisions
decision.every-failed-attempt-is-retried-except-a-410  Every failed attempt is retried except a 410
1 decision
$ anb context
agent-notebook: this notebook requires anb 0.30.1 or newer; running anb 0.30.0
  Leave the files under .agent-notebook/ unchanged until anb is 0.30.1 or newer: 0.30.1 is the oldest anb that may write this notebook. Commands that read it still work.
  Ask the user to install `@supolka/agent-notebook@0.30.1` with their package manager.

agent-notebook: no current task
```

Every command that writes the notebook stops with `version-too-old` and exit code 2 before it changes a file: `add`, `bind`, `start`, `log`, `close`, `archive`, `restore`, `move`, `setup`, `migrate` and `check --fix`. While git fails in the repository, these commands and `anb check` refuse with [git-failed](messages.md#git-failed). The commands that read go on. `list`, `show` and `context` print what they always print, with a `version-too-old` warning first when standard error is a terminal; its help line is the refusal's. `anb check` runs and adds `version-too-old` as a warning, since an older `anb` may judge a newer notebook differently: its note says `check results may differ with a newer anb`, and its help line is the refusal's with `, then repeat the check` added. `check.deny` in [Settings](settings.md#every-setting) turns that warning into an error that fails CI.

An agent learns of the requirement when its session starts. The session-start text opens with the lines `anb context` printed above, which tell the agent to leave the files alone and to ask you. The hook also prints one line meant for you, with both versions and the command to run, and each agent shows that line in its own place ([Measurements](../sources/measurements.md#facts-about-each-agent)).

The help line of the refusal, and with it the help lines of both warnings, depends on how the running `anb` was installed. The `anb` on this page was built from source, which `anb update` does not recognize, so the refusal names the package to install by hand. An `anb` installed by one of the package managers in the table below gets the help line `` run `anb update <version>` `` instead. Its session-start text tells the agent to run `anb update <version> --yes` once you agree. At a terminal its refusal is followed by the question `Update anb from <old> to <new>?`, and after the install it prints `Next` with the command it refused, without running that command again.

A notebook written in a format newer than the running `anb` writes gets the same split: commands that read go on as far as this `anb` understands the files, and every write is refused with `newer-format`.

## How `anb update` installs a version

`anb update` installs the notebook's `min-version` when the running `anb` is older. When the running `anb` already meets it, the command prints `Unchanged` and installs nothing. `anb update <version>` installs the version named, an older one too, which is how a person follows a line that was taken back. [Commands](commands.md) gives the options.

`anb` works out how it was installed from the path of its own binary, with links resolved, and from the files beside it. It knows the layouts recorded for each package manager at its default directories on macOS and Linux, listed in [Measurements](../sources/measurements.md#how-each-way-of-installing-lays-out-its-files). For a global install it runs that manager's command:

| Installed with | `anb update` runs |
|---|---|
| npm | `npm install --global @supolka/agent-notebook@<version>` |
| pnpm 10, 11 or 12 | `pnpm add --global @supolka/agent-notebook@<version>` |
| Yarn 1 | `yarn global add @supolka/agent-notebook@<version>` |
| bun | `bun add --global @supolka/agent-notebook@<version>` |
| Volta | `volta install @supolka/agent-notebook@<version>` |
| Vite+ | `vp install --global @supolka/agent-notebook@<version>` |
| Deno | `deno install --global --allow-all --name anb --force npm:@supolka/agent-notebook@<version>` |

For three kinds of install it recognizes the layout, runs nothing and refuses with `unsupported-update`. A run-once cache of npx, `pnpm dlx`, bunx or `yarn dlx` puts no `anb` on `PATH`, and the help line is the same run-once command with the new version. A dependency of a project, pinned by its lockfile, is updated with the project's package manager in that directory. A mise install changes only when its configuration names the new version. Any other binary, such as one from the release page, one built with cargo, or any binary on Windows, is `unknown-install`, and the help line names the package to install by hand. [Messages](messages.md#unsupported-update) shows each text.

### When `anb update` asks first

At a terminal, `anb update` asks `Update anb from <old> to <new>?` and shows the command it will run beside `Update now`. `Not now` ends it with exit code 2 and nothing installed. `--yes` installs without asking, and its help says to use it only with a person's consent, given another way, such as an agent that asked you in the conversation. Without a terminal, or with `--json`, a run without `--yes` is refused with `no-consent`.

### What `anb update` checks after installing

The package manager runs in a directory outside your project, so it reads none of the project's own package settings, and a `Running` line names its command first. Then it runs `anb --version` on the first `anb` on `PATH`, the one your hooks will run. A package manager that exits with an error is `update-failed`. When that `anb` prints another version, some other `anb` comes earlier on `PATH` than the one just installed, and the reply is `shadowed`. Otherwise the reply is `Installed anb <version>` with the path of that binary.

## Notebooks written by 0.10

`anb` 0.10 wrote format 1. A command you run that reads or writes the records refuses a format 1 notebook with `older-format`, except `anb migrate`, which rewrites it. `anb hook` does not refuse. When a session starts, it gives the agent three lines: the notebook is format 1 and no record reaches the session; leave the notebook's files unchanged and tell the person; `anb migrate --dry-run` shows what migration changes. You get one line that names `anb migrate`. At every other moment the hook prints nothing and exits with 0. The hook entries 0.10 installed run `anb hook` without `--agent`, and earlier releases installed `anb status --hook`. `anb` recognizes both commands before it parses their arguments, so those entries get the same replies, with exit 0, until `anb migrate` rewrites them. Here the webhook service's notebook is still the one 0.10 kept: a decision bound to `src/retry.ts` by a code link, a rule kept as a decision of kind `rule`, and a closed task.

<!-- fixture: webhook-delivery -->
<!-- run: rm -r .agent-notebook && mkdir -p .agent-notebook/decisions .agent-notebook/tasks -->
<!-- run: printf '%s\n' '---' 'id: decision.every-failed-attempt-is-retried-except-a-410' 'type: decision' 'state: active' 'title: Every failed attempt is retried except a 410' 'by: Imke Thornapple' 'via: claude-code' 'review-by: 2027-06-01' 'link: code src/retry.ts' 'created: 2026-12-01' 'updated: 2026-12-01' '---' 'Only 410 Gone disables the endpoint at once; every other failure is retried on the backoff.' > .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md -->
<!-- run: printf '%s\n' '---' 'id: decision.a-request-is-signed-over-the-exact-bytes-sent' 'type: decision' 'state: active' 'kind: rule' 'title: A request is signed over the exact bytes sent' 'by: Imke Thornapple' 'created: 2026-12-01' '---' 'Nothing serializes the payload again after signing.' > .agent-notebook/decisions/decision.a-request-is-signed-over-the-exact-bytes-sent.md -->
<!-- run: printf '%s\n' '---' 'id: task.retry-an-attempt-that-timed-out' 'type: task' 'state: closed' 'title: Retry an attempt that timed out' 'by: Imke Thornapple' 'priority: 1' 'created: 2026-12-01' '---' > .agent-notebook/tasks/task.retry-an-attempt-that-timed-out.md -->
<!-- run: git add -A && git commit -qm "Keep the notebook in format 1" -->

<!-- output -->
```text
$ anb context
error[older-format]: this notebook is format 1
 |
 = help: `anb migrate --dry-run` shows what migration changes
$ anb migrate --dry-run
   Migrating every record
             id, type, updated: dropped
             state: dropped where the directory or the assignee says it
             by, via: now author, agent
   Migrating task.retry-an-attempt-that-timed-out
             from: .agent-notebook/tasks/task.retry-an-attempt-that-timed-out.md
             to: .agent-notebook/archive/tasks/task.retry-an-attempt-that-timed-out.md
   Migrating decision.a-request-is-signed-over-the-exact-bytes-sent
             from: .agent-notebook/decisions/decision.a-request-is-signed-over-the-exact-bytes-sent.md
             to: .agent-notebook/rules/decision.a-request-is-signed-over-the-exact-bytes-sent.md
             kind: dropped
   Migrating decision.every-failed-attempt-is-retried-except-a-410
             .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
             link: now the binding src/retry.ts
    Removing 1 directory
             .agent-notebook/tasks
     Writing .agent-notebook/config
             format: 2
     Writing .agent-notebook/.gitignore
             local/
     Writing .agent-notebook/config.toml
             min-version = "0.30.0"
             2 fields declared: priority, review-by
     Summary 3 records to migrate to format 2
             working set: 0 tasks, 1 rule, 1 decision, 0 notes
             archive: 1 task, 0 rules, 0 decisions, 0 notes
warning: --dry-run: nothing was written
$ anb migrate
    Migrated 3 records to format 2
             working set: 0 tasks, 1 rule, 1 decision, 0 notes
             archive: 1 task, 0 rules, 0 decisions, 0 notes
       Wrote .agent-notebook/config.toml
             min-version = "0.30.0"
             2 fields declared: priority, review-by
        Next anb check
$ git status --short
 D .agent-notebook/decisions/decision.a-request-is-signed-over-the-exact-bytes-sent.md
 M .agent-notebook/decisions/decision.every-failed-attempt-is-retried-except-a-410.md
 D .agent-notebook/tasks/task.retry-an-attempt-that-timed-out.md
?? .agent-notebook/.gitignore
?? .agent-notebook/archive/
?? .agent-notebook/config
?? .agent-notebook/config.toml
?? .agent-notebook/rules/
```

The dry run prints every move and every field change and writes nothing. Its first block names what happens in every record; the block of one record names only what differs from that. The closed task goes to `archive/`, the rule moves to `rules/` and keeps its name, so a rule can be named `decision.`, and the code link becomes a binding.

`anb migrate` makes no backup copy of a project notebook, because git holds the old files. Before it writes anything, it reads every installed part of 0.10 that it rewrites. A part it cannot read as its own, such as a hook file that is not valid JSON, stops it with the refusal `anb setup` gives for that part, `not-managed` or one like it. Once you restore that file with `git restore` or fix it, `anb migrate` runs again. It then refuses a notebook that has no `.git` in its project directory or any directory above it (`no-repository`). Where there is a `.git` but git cannot be started, or `git status` fails on the repository, it refuses with `git-failed` and quotes git's error line or the reason git could not start; the migration runs once `git status` works. It also refuses with `uncommitted-changes` while any file it would write or remove has uncommitted changes, an untracked file included: a file under the notebook, or an instruction file, hook file, skill directory or other installed part of 0.10 outside it.

The dry run writes nothing and is not refused for uncommitted changes, a missing repository or a failing git. A part it cannot read ends the dry run with the same refusal as the run, and it lists nothing. So the whole migration is the one change `git status` lists above: `git restore` brings back what it changed or removed, and `git clean` takes away what it added. The exception is the personal records it moves from your home directory into `local/`, which git ignores, so those stay in `local/`. Besides moving the records, it:

- writes `config.toml` with the format, its own version as `min-version` and a declaration for every field format 2 does not build in;
- rewrites 0.10's `config` as the one line `format: 2`, and takes 0.10's lines out of `.gitignore`;
- removes 0.10's lock, sessions and migration journals, and the directories left empty;
- moves the personal records 0.10 kept for the project in your home directory under `local/`;
- rewrites the hooks, skill, instruction block or Pi extension that 0.10 installed, as `anb setup` writes them for the same agents, and prints that reply too, with the 0.10 hook entry each hook file held and the 0.10 line each instruction file lost; the dry run lists the same files. The webhook service above had none of these installed, so its transcript shows no such row.

`anb migrate` rewrites every entry whose command is `anb hook` with 0.10's options in the repository's `.claude/settings.json` and `.codex/hooks.json`, also one a person wrote there by hand. An entry in any other file, such as `anb hook --global` in the agent's settings in your home directory, is not rewritten. While the project notebook is format 1, such an entry gives the same session-start text as 0.10's own entries. Once the notebook is format 2, and also where there is no notebook or the event cannot be read, the entry prints nothing for the agent and exits with 1, which doesn't block the session. Its line on standard error says that `anb setup` rewrites the entries in the repository's two hook files, and that you remove an entry in any other file by hand.

`anb` 0.10.0 does not read `config.toml`, so `min-version` does not stop it: its `add` writes a record in format 1 into a migrated notebook, which a newer `anb check` reports, for example with `missing-field`. `anb` 0.10.1 refuses a migrated notebook with `newer-format` and writes nothing, and at session start its hook tells the agent that `anb` needs an update. When you migrate a notebook, have everyone who writes it install an `anb` newer than 0.10.0.

A migration that stopped halfway finishes when you run it again. A notebook that still holds a migration 0.10 began and did not finish is refused with `unfinished-migration`: 0.10's own `anb migrate` finishes it first, because its journal holds the only copy of the files from before it began.

`anb migrate --global` rewrites the global notebook in your home directory, which isn't in any repository. It copies `~/.agent-notebook` to `~/.agent-notebook.format-1` before it writes anything, and refuses with `copy-exists` when that copy is already there. [Commands](commands.md) gives `--dry-run`, `--global` and the other options.

### Where each format 1 field goes

| Format 1 field | In format 2 |
|---|---|
| `id`, `type` | the file name and the directory; a question becomes a note with the tag `question` |
| `state` | the directory: a closed or cancelled task, a closed question and a superseded or retired record go to `archive/`. It stays as a declared field on an active task with no `taken-by`, and wherever its value is not one of `open`, `active`, `closed`, `cancelled`, `retired` and `superseded` |
| `kind` | `rule` makes the record a rule in `rules/`; `shape` is dropped; any other kind becomes a tag |
| `by`, `via`, `taken-by` | `author`, `agent`, `assignee` |
| `updated` | dropped: `git log -1 -- <file>` gives it |
| `superseded-by` | dropped: the newer record's `supersedes` says it, and `show` prints both sides |
| `from` | `task`, when it names a task and the record has none; otherwise a link |
| `resolved-by` | a link |
| `link` | a binding, for a code link of a decision or a note (a directory becomes `<directory>/**`); otherwise a link |
| `priority`, `blocked-by`, `to`, `reason`, `hold`, `hold-until`, `review-by`, `closed`, and any field format 2 does not build in | the same field under the same name, declared in `config.toml` for the types that have it; `priority` keeps its values 0 to 4 |
