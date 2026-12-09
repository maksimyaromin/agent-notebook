---
title: Bring your team along
description: 'One person sets the notebook up and commits it, and every teammate''s clone gets the rules, the tasks in progress and the method''s settings with git pull. What each person does on their clone, which version of anb they run, and how a handoff works.'
---

You've set agent-notebook up in a repository and want the team on it, or a teammate has and you're joining. One person sets it up once and commits what setup writes. From then on each teammate's clone gets the rules, the tasks in progress and the method's settings with `git pull`. Their agent receives them once `anb` is installed on their machine and the agent's own step is done: [Codex](https://github.com/openai/codex) asks a person to review the project's hooks, and [Pi](https://github.com/earendil-works/pi) asks them to trust the project. What each person keeps for themselves stays on their machine.

<!-- fixture: webhook-delivery -->

## What your team shares

In the webhook delivery service from [Try it in one repository](../start/try-it-in-one-repository.md), the team works in [Claude Code](https://code.claude.com/docs/en/overview) and Codex and runs its CI on GitHub. The repository has no agent files yet, so `--agent` and `--ci` name what setup would otherwise find, and one command sets both agents up on one notebook:

<!-- output -->
```text
$ anb setup --agent claude-code --agent codex --ci github
   Unchanged .agent-notebook/config.toml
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

Commit every file in that list. Here is who gets each part of a team's setup, and what stays with one person:

| Path | Who gets it |
|---|---|
| `.agent-notebook/`, its records and `config.toml` | everyone, with `git pull` |
| `.claude/`, `.codex/`, `.agents/skills/anb/`, and the block setup writes into `CLAUDE.md` and [`AGENTS.md`](https://agents.md/) | everyone's agents |
| the team's paragraph in `CLAUDE.md` or `AGENTS.md` that tells the agent which results of its method to record | everyone's agents |
| a method's settings file, named in `extends` in `config.toml` | everyone, with `git pull`: the file is in the repository |
| `.github/workflows/agent-notebook.yml` | CI, on every pull request |
| `.agent-notebook/local/` | one clone only: its settings, personal records, session state and working files; `.agent-notebook/.gitignore` keeps it out of git |
| the global notebook, `~/.agent-notebook/` | one person, in every project on their machine |
| `.git/hooks/pre-push` | one clone only: `anb setup --git-hook` writes it in the clone that wants the check before a push |

Adding an agent later is the same command with that agent's name. Setup writes only its own parts of a file, so the team's own lines in `CLAUDE.md`, `AGENTS.md` and the settings files stay as they are. [Setup](../documentation/setup.md) lists what it writes for each agent and how `--remove` takes it out, and [Personal and global notebooks](../documentation/personal-and-global-notebooks.md) covers what stays with one person.

<!-- run: git add -A && git commit -qm "Set up agent-notebook for Claude Code and Codex" -->

## Joining a repository that has a notebook

A teammate who clones the repository has the records, the hooks and the team's paragraph already. The rest happens on their machine:

- Install `anb` so that the hooks find it: `npm install -g @supolka/agent-notebook`. The other ways to get the binary are in [Setup](../documentation/setup.md).
- In Codex, review the project's hooks. In Pi, trust the project. Until then the agent runs no hook of the project. [When nothing arrived](when-nothing-arrived.md) gives the order in which to look when a session received nothing.

To see whether a clone has every part, run `anb setup --check`: it lists each part setup installs and writes nothing. A part that differs from what setup writes ends in `setup-differs` and exit 1. A part that is missing shows as `Writing` and the command exits 0, so read the list.

## Which `anb` each person runs

`min-version` in `.agent-notebook/config.toml` names the oldest `anb` that may write the notebook. Any newer one writes it too. An older one reads it and refuses to write, and tells the person and their agent which version to install. The CI job runs the version of `anb` that wrote it.

To move the team to a new release, one person installs it, runs `anb setup` again and commits the result. Setup raises `min-version` and the version in the job, and writes no job the team hasn't installed. Everyone else runs `anb update` after their next pull: it installs the version the notebook requires and, at a terminal, asks before it does. [Versions](../documentation/versions.md) covers what an older `anb` does in a session.

## Check before a merge or a push

The job setup wrote runs `anb check` on every pull request. A team without CI, or one that wants the answer before code leaves a laptop, adds `anb setup --git-hook` on each clone, and git runs the same check before every `git push` from that clone. [Hold a push until a person confirms](../recipes/hold-a-push-until-a-person-confirms.md) shows a refused push in full.

## Handing work to a colleague

Alice Baker starts the Retry-After change on a branch, logs where she stopped, and keeps a file of sample responses with the task:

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

The commit holds the task, its log and the branch `start` wrote into it. A clone of the branch stands in for Imke Thornapple's machine. Its notebook has no `local/`, and `anb context` finds the task by the checked-out branch, with no `anb start`:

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

The session-start text Imke's agent receives is the one `anb context` printed in her clone. Alice's sample file stayed on her machine, and so would her personal rules and settings. Anything Imke needs from that file goes into the task's body, its log or a note before the push. [Start in one agent, finish in another](../recipes/start-in-one-agent-finish-in-another.md) follows the same handoff from Claude Code to Codex.

[Setup](../documentation/setup.md) covers what setup writes for each agent and for CI, with `--check` and `--remove`. [Versions](../documentation/versions.md) covers `min-version`, `anb update` and the consent it asks for, and [Check](../documentation/check.md) the check in CI and before a push. [Tasks](../documentation/tasks.md) says how a session finds the current task and where a task's working files go.
