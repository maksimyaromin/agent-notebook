---
title: Bring your team along
description: 'Roll a notebook out to a team: what one person commits, what each person does on their own clone, one anb version for everyone, the check before a merge, and what a handoff carries.'
---

One person runs `anb setup` once for every agent the team uses and commits what it writes. From then on each clone gets the records, the hooks and the CI job with `git pull`, and each person installs anb and does what their own agent asks before it runs a project's hooks. A teammate who picks up your branch gets the task, its log and the branch; what you kept under `local/` stays on your machine.

<!-- fixture: webhook-delivery -->

## What a team commits

Setup takes the agents it finds in the repository, and `--agent` names them where it finds none. It installs a CI job where it finds CI when it creates the notebook, and after that only where the job is installed already or `--ci` names it. Named once for each, two agents share one notebook:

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

Every file in that list is committed. Two things never are:

| Path | Why it stays out of git |
|---|---|
| `.agent-notebook/local/` | one machine's settings, personal records, session state and working files; `.agent-notebook/.gitignore` keeps it out |
| `.git/hooks/pre-push` | git hooks belong to one clone; `anb setup --git-hook` writes it in the clone that wants the check before a push |

Adding an agent later is the same command with that agent's name. Setup writes only its own parts of a file, so the team's own lines in `CLAUDE.md`, `AGENTS.md` and the settings files stay as they are. [Setup](../documentation/setup.md) lists what it writes for each agent and how `--remove` takes it out.

<!-- run: git add -A && git commit -qm "Set up agent-notebook for Claude Code and Codex" -->

## What each person does on a clone

- Install anb so that the hooks find it: `npm install -g @supolka/agent-notebook`. The other ways to get the binary are in [Setup](../documentation/setup.md).
- In Codex, review the project's hooks; in Pi, trust the project. Until then the agent runs no hook of the project. [When nothing arrived](when-nothing-arrived.md) gives the order in which to look when a session received nothing.

`anb setup --check` on a clone lists each part setup installs and writes nothing. A part that differs from what setup writes ends in `setup-differs` and exit 1; a part that is missing shows as `Writing` and the command exits 0, so read the list.

## One version for everyone

`min-version` in `.agent-notebook/config.toml` names the oldest anb that may write the notebook, and the CI job setup writes runs that version. [Versions](../documentation/versions.md) says what an older anb does with the notebook and in a session.

To move the team to a new release, one person installs it, runs `anb setup` again, which raises `min-version` and the version in the job and writes no job the team has not installed, and commits the result. Everyone else runs `anb update` after their next pull: it installs the version the notebook requires and, at a terminal, asks before it does.

## Check before a merge or a push

The job setup wrote runs `anb check` on every pull request. A team without CI, or one that wants the answer before code leaves a laptop, adds `anb setup --git-hook` on each clone, which runs the same check before every `git push`. [Check](../documentation/check.md) covers what the check reads and prints. [Hold a push until a person confirms](../recipes/hold-a-push-until-a-person-confirms.md) shows a refused push in full.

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

`start` wrote the branch into the task, and `show` lists the working file beside it. The commit carries the task with its log. A clone of the branch stands in for Imke Thornapple's machine. Its notebook has no `local/`, and with no `anb start` it finds the task by the checked-out branch:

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

The session-start text Imke's agent receives is the one `anb context` printed in her clone. Alice's sample file stayed on her machine, and so would her personal rules and settings. Anything Imke needs from that file goes into the task's body, its log or a note before the push.

The same handoff was run between two agents: Claude Code 2.1.339 started the task, logged and pushed the branch, and Codex 0.174.0, on a second clone, received the task and its last log entry at session start, on 2026-12-08. In that run Codex's hook review was skipped with Codex's own flag for it, and a personal rule written under `local/` on the first clone did not reach the second. [Start in one agent, finish in another](../recipes/start-in-one-agent-finish-in-another.md) tells that run.

## Documentation for this page

- [Setup](../documentation/setup.md): what setup writes for each agent and CI, `--check` and `--remove`.
- [Versions](../documentation/versions.md): `min-version`, `anb update` and the consent it asks for.
- [Check](../documentation/check.md): the check in CI and before a push.
- [Tasks](../documentation/tasks.md): how a session finds the current task, and working files under `local/files`.
- [Personal and global notebooks](../documentation/personal-and-global-notebooks.md): what stays under `local/` and in the home directory.
