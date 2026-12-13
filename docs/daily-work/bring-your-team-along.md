---
title: Bring your team along
description: 'One person sets the notebook up and commits it, and every teammate''s clone gets the rules, the tasks in progress and the method''s settings with git pull. What each person does on their own clone, which version of anb they run, and how a handoff works.'
---

One person sets agent-notebook up in a repository and commits what setup writes. After that, every clone gets the rules, the tasks in progress and the method's settings with `git pull`. A teammate's agent starts receiving them once `anb` is installed on their machine and they've done the one step their agent asks for: Codex wants a person to review the project's hooks, and Pi wants the project trusted. Whatever each person keeps for themselves stays on their machine.

<!-- fixture: webhook-delivery -->

## What your team shares

The team behind the webhook delivery service from the [Quickstart](../start/quickstart.md) works in Claude Code and Codex and runs its CI on GitHub. The repository has no agent files yet, so `--agent` and `--ci` tell setup what it would otherwise find by itself. One command sets up both agents on the same notebook:

<!-- output -->
```text
$ anb setup --agent claude-code --agent codex --ci github
       Wrote .agent-notebook/config.toml
             min-version = "0.30.1", was "0.30.0": an older anb reads this notebook and does not write it
   Unchanged .agent-notebook/.gitignore
       Wrote .claude/settings.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .claude/skills/anb/
       Wrote CLAUDE.md
             the agent-notebook block
       Wrote .codex/hooks.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .agents/skills/anb/
       Wrote AGENTS.md
             the agent-notebook block
       Wrote .github/workflows/agent-notebook.yml
```

Commit every file in that list. This is who ends up with each part of the setup, and what stays with one person:

| Path | Who gets it |
|---|---|
| `.agent-notebook/`, its records and `config.toml` | everyone, with `git pull` |
| `.claude/`, `.codex/`, `.agents/skills/anb/`, and the block setup writes into `CLAUDE.md` and `AGENTS.md` | everyone's agents |
| the team's paragraph in `CLAUDE.md` or `AGENTS.md` that tells the agent which results of its method to record | everyone's agents |
| a method's settings file, named in `extends` in `config.toml` | everyone, with `git pull`: the file is in the repository |
| `.github/workflows/agent-notebook.yml` | CI, on every pull request |
| `.agent-notebook/local/` | one clone only: its settings, personal records, session state and working files; `.agent-notebook/.gitignore` keeps it out of git |
| the global notebook, `~/.agent-notebook/` | one person, in every project on their machine |
| `.git/hooks/pre-push` | one clone only: `anb setup --git-hook` writes it in the clone that wants the check before a push |

To add an agent later, run the same command with that agent's name. Setup only writes its own parts of a file, so your own lines in `CLAUDE.md`, `AGENTS.md` and the settings files stay as they are. [Setup](../documentation/setup.md#what-setup-writes) lists what it writes for each agent and [how `--remove` takes it out](../documentation/setup.md#remove-setup), and [Personal and global notebooks](../documentation/personal-and-global-notebooks.md) covers what stays with one person.

<!-- run: git add -A && git commit -qm "Set up agent-notebook for Claude Code and Codex" -->

## Joining a repository that has a notebook

When you clone a repository that has a notebook, you already have the records, the hooks and the team's paragraph. What's left happens on your machine:

- Install `anb` so that the hooks can find it: `npm install -g @supolka/agent-notebook`. [Setup](../documentation/setup.md#install-anb) has the other ways to get the binary.
- In Codex, review the project's hooks. In Pi, trust the project. Until you do, the agent runs none of the project's hooks. If a session still receives nothing, [When nothing arrived](when-nothing-arrived.md) tells you where to look, in order.

If part of your team will work without `anb`, wrap the hook command in a guard that looks for `anb` first, so that their sessions run nothing. Setup keeps a wrapped entry as its own ([Setup](../documentation/setup.md#what-setup-writes)).

To check that your clone has every part, run `anb setup --check`. It lists each part setup installs and writes nothing. A part that differs from what setup would write ends in `setup-differs` and exit 1. A part that's missing shows as `Writing` and the command exits 0, so read the list as well as the exit code.

## Which `anb` each person runs

`min-version` in `.agent-notebook/config.toml` names the oldest `anb` that may write to the notebook. Anything newer can write too. An older `anb` still reads the notebook, but it refuses to write and tells the person and their agent which version to install. The CI job runs the version of `anb` that wrote the job.

To move the team to a new release, one person installs it, runs `anb setup` again and commits the result. Setup raises `min-version` and the version in the CI job, and it doesn't add a job the team never installed. Everyone else runs `anb update` after their next pull, which installs the version the notebook requires and, in a terminal, asks before it does. [Versions](../documentation/versions.md#what-an-older-anb-does) covers what an older `anb` does in a session.

## Check before a merge or a push

The CI job that setup wrote runs `anb check` on every pull request. If you have no CI, or you want the answer before code leaves your laptop, run `anb setup --git-hook` in your clone, and git runs the same check before every `git push` from there. [Hold a push until a person confirms](../recipes/hold-a-push-until-a-person-confirms.md#push-a-change-under-a-decision) shows a refused push in full.

## Hand work to a colleague

Alice Baker starts the `Retry-After` change on a branch, logs where she stopped, and keeps a file of sample responses with the task:

<!-- run: git switch -q -c retry-after -->
<!-- output -->
```text
$ anb add task "Honour Retry-After on 429 and 503" --body "An endpoint that answers 429 or 503 with Retry-After asks for a later attempt; the backoff ignores it."
       Added task.honour-retry-after-on-429-and-503
             .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
             author: Alice Baker (git user.name)
$ anb start honour retry
     Started task.honour-retry-after-on-429-and-503
             .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
             assignee: Alice Baker
             branch: retry-after, written to the task
$ anb log "next() takes the Retry-After value. Left: the HTTP-date form and a cap of one day."
      Logged task.honour-retry-after-on-429-and-503
             2026-12-01 Alice Baker: next() takes the Retry-After value. Left: the HTTP-date form and a cap of one day.
$ mkdir -p .agent-notebook/local/files/task.honour-retry-after-on-429-and-503 && echo "429 bodies from three customers" > .agent-notebook/local/files/task.honour-retry-after-on-429-and-503/samples.txt
$ anb show task.honour-retry-after-on-429-and-503
task.honour-retry-after-on-429-and-503
  type: task
  file: .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
  files: .agent-notebook/local/files/task.honour-retry-after-on-429-and-503/samples.txt (32 bytes)

---
title: Honour Retry-After on 429 and 503
author: Alice Baker
assignee: Alice Baker
created: 2026-12-01
branch: retry-after
---
An endpoint that answers 429 or 503 with Retry-After asks for a later attempt; the backoff ignores it.
- 2026-12-01 Alice Baker: next() takes the Retry-After value. Left: the HTTP-date form and a cap of one day.
$ git add -A && git commit -qm "Start the Retry-After change"
```

The commit contains the task, its log, and the branch that `start` wrote into it. To stand in for Imke Thornapple's machine, we clone the branch. The clone's notebook has no `local/`, and `anb context` still finds the task from the checked-out branch, without anyone running `anb start`:

<!-- output -->
```text
$ git clone -q --branch retry-after . ../colleague-clone
$ ls -a ../colleague-clone/.agent-notebook
.
..
.gitignore
config.toml
decisions
notes
rules
tasks
$ cd ../colleague-clone && anb context
agent-notebook: the current task is task.honour-retry-after-on-429-and-503
  Title: Honour Retry-After on 429 and 503
  Last log entry (2026-12-01, Alice Baker): next() takes the Retry-After value. Left: the HTTP-date form and a cap of one day.
  File: .agent-notebook/tasks/task.honour-retry-after-on-429-and-503.md
```

Imke's agent starts its session with that same text. Alice's file of samples stayed on her machine, and so would her personal rules and settings. What Imke needs from that file goes into the task's body, its log or a note before the push. [Start in one agent, finish in another](../recipes/start-in-one-agent-finish-in-another.md) follows the same handoff from Claude Code to Codex.

[Setup](../documentation/setup.md) covers what setup writes for each agent and for CI, with `--check` and `--remove`. [Versions](../documentation/versions.md) covers `min-version`, `anb update` and the consent it asks for, and [Check](../documentation/check.md) the check in CI and before a push. [Tasks](../documentation/tasks.md) says how a session finds the current task and where a task's working files go.
