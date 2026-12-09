<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./apps/docs/public/brand/anb-lockup-full-dark.svg" />
    <img alt="supolka(agent-notebook)" src="./apps/docs/public/brand/anb-lockup-full-light.svg" width="340" />
  </picture>
  <br />
  One notebook for your team and all its coding agents.<br />
  <a href="https://agent-notebook.supolka.dev"><b>Documentation</b></a>
</p>

<p align="center">
  <a href="https://github.com/maksimyaromin/agent-notebook/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/maksimyaromin/agent-notebook/actions/workflows/ci.yml/badge.svg" /></a>
  <a href="./LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-667aeb?style=flat-square" /></a>
</p>

A team that works with coding agents decides things all day, in plans, in reviews and in the sessions themselves. agent-notebook is one notebook for what it decides, shared by everyone on the team and every agent they use. What one session decided comes to the next one when its work needs it, whoever runs it, in [Claude Code](https://code.claude.com/docs/en/overview), [Codex](https://github.com/openai/codex) or [Pi](https://github.com/earendil-works/pi). Your agent writes the notebook as it works, at the steps you named for it once, such as a plan that picks a design.

A decision about a piece of code can't go stale without anyone noticing. When someone changes the code it's about, a check fails and names the decision, and it keeps failing until someone says whether the decision still holds.

Claude Code keeps an auto memory of what you tell it, and Codex can keep memories of its own. Each of those belongs to one agent and stays on one machine. A rule your Claude Code session recorded in the notebook comes to your teammate's Codex session.

## Install

```sh
npm install -g @supolka/agent-notebook
```

The package needs Node.js 20 or later and installs the native binary for the platform; [GitHub releases](https://github.com/maksimyaromin/agent-notebook/releases) carry the same binaries. The command is `anb`, and `anb update` installs the version a repository requires.

## Set up

```sh
anb setup
```

Setup finds the agents the repository uses and shows every file before it writes one; `--yes` writes them without asking. It adds to what's there and leaves your code alone. `anb setup --remove` takes it out again and keeps the notebook.

## What you can do with it

- [Stop a change that leaves a decision behind](https://agent-notebook.supolka.dev/#stop-a-change-that-leaves-a-decision-behind): `anb check` fails and names the decision until the branch says whether it still holds.
- [Get a decision when you touch its code](https://agent-notebook.supolka.dev/#get-a-decision-when-you-touch-its-code): the first time in a session the agent works with a file, it gets the rules and decisions bound to that file.
- [Let your process write the notebook](https://agent-notebook.supolka.dev/#let-your-process-write-the-notebook): a paragraph in `CLAUDE.md` or [`AGENTS.md`](https://agents.md/) names the steps where your agent records a rule or a decision.
- [Pick up a change in another agent, on another machine](https://agent-notebook.supolka.dev/#pick-up-a-change-in-another-agent-on-another-machine): a session on a task's branch opens on the task and its last log entry.

[Try it in one repository](https://agent-notebook.supolka.dev/start/try-it-in-one-repository/) runs these steps from setup to removal. The [recipes](https://agent-notebook.supolka.dev/recipes/) show the notebook with [Spec Kit](https://github.com/github/spec-kit), [Superpowers](https://github.com/obra/superpowers), [OpenSpec](https://github.com/Fission-AI/OpenSpec), [Matt Pocock's skills](https://github.com/mattpocock/skills) and a team's own method. [Records](https://agent-notebook.supolka.dev/documentation/records/) describes the format, [Settings](https://agent-notebook.supolka.dev/documentation/settings/) every setting, and [Commands](https://agent-notebook.supolka.dev/documentation/commands/) every command.

This repository keeps its own notebook. [Change agent-notebook](https://agent-notebook.supolka.dev/contributing/change-agent-notebook/) explains the implementation and the checks a change passes.

By [Maksim Yaromin](https://github.com/maksimyaromin) · [MIT license](LICENSE)
