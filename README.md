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

You already have a way of working: a short design before the code, a review, conventions said aloud. agent-notebook keeps what you decide in one notebook in the repository, for every person and every agent that works there. You add one paragraph to your agent's instructions that names the steps of your work it should write down, such as a design that picks an option, and from then on your agent records the rules and decisions as it works. Every session gets them when its work needs them, yours or a teammate's, in any coding agent.

A decision about a piece of code is bound to the lines that carry it out. When someone changes the code it's about, a check fails and names the decision, and it keeps failing until someone says whether the decision still holds.

Claude Code's auto memory and the memories Codex can keep each stay with one agent on one machine. A rule your Claude Code session recorded in the notebook comes to a Codex session, yours on another machine or a teammate's.

## Install

```sh
npm install -g @supolka/agent-notebook
```

The package needs Node.js 20 or later and installs the native binary for the platform; [GitHub releases](https://github.com/maksimyaromin/agent-notebook/releases) carry the same binaries. The command is `anb`, and `anb update` installs the version a repository requires.

## Set up

```sh
anb setup
```

Setup finds the agents the repository uses and shows every file before it writes one; `--yes` writes them without asking. It installs hooks for [Claude Code](https://code.claude.com/docs/en/overview), [Codex](https://github.com/openai/codex) and [Pi](https://github.com/earendil-works/pi), and any agent that reads [`AGENTS.md`](https://agents.md/) gets a block there that tells it to run `anb context`. It adds to what's there and leaves your code alone. `anb setup --remove` takes it out again and keeps the notebook.

## What you can do with it

- [Let your process write records](https://agent-notebook.supolka.dev/#let-your-process-write-records): one paragraph in `CLAUDE.md` or `AGENTS.md` names the steps of your work, and your agent records the rules and decisions they settle.
- [Get a decision when you touch its code](https://agent-notebook.supolka.dev/#get-a-decision-when-you-touch-its-code): the first time in a session the agent works with a file, it gets the rules and decisions bound to that file.
- [Stop a change that leaves a decision behind](https://agent-notebook.supolka.dev/#stop-a-change-that-leaves-a-decision-behind): `anb check` fails and names the decision until the branch says whether it still holds.
- [Pick up a change in another agent, on another machine](https://agent-notebook.supolka.dev/#pick-up-a-change-in-another-agent-on-another-machine): a session on a task's branch starts with the task and its last log entry.

[Try it in one repository](https://agent-notebook.supolka.dev/start/try-it-in-one-repository/) runs these steps from setup to removal. The [recipes](https://agent-notebook.supolka.dev/recipes/) make the same change with a process of your own, with methods and skill packs that other people published, across several agents, and from a script that hands out the work. [Records](https://agent-notebook.supolka.dev/documentation/records/) describes the format, [Settings](https://agent-notebook.supolka.dev/documentation/settings/) every setting, and [Commands](https://agent-notebook.supolka.dev/documentation/commands/) every command.

This repository keeps its own notebook. [Change agent-notebook](https://agent-notebook.supolka.dev/contributing/change-agent-notebook/) explains the implementation and the checks a change passes.

By [Maksim Yaromin](https://github.com/maksimyaromin) · [MIT license](LICENSE)
