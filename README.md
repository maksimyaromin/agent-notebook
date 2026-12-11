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

You already have a way of working with your agent: maybe a short design before the code, a review after it, a few conventions you keep repeating. agent-notebook keeps what you decide along the way in one notebook in your repository, for everyone who works there and every agent they use.

Your agent does the writing. You tell it once which steps of your work are worth recording, in a paragraph in `CLAUDE.md` or `AGENTS.md`. From then on it writes down the rules and decisions as you make them, and every later session gets the ones its work needs, yours or a teammate's, in any coding agent.

A decision about a piece of code can be bound to the lines that carry it out. When someone changes those lines, `anb check` fails and names the decision, and it keeps failing until someone says whether the decision still holds.

Claude Code's auto memory and the memories Codex can keep each stay with one agent on one machine. The notebook is in the repository, so a rule your Claude Code session recorded reaches a Codex session too, yours on another machine or a teammate's.

## Install

```sh
npm install -g @supolka/agent-notebook
```

The package needs Node.js 20 or later and installs the native binary for your platform. [GitHub releases](https://github.com/maksimyaromin/agent-notebook/releases) have the same binaries for a machine without Node.js. The command is `anb`, and `anb update` installs the version a repository requires.

## Set up

```sh
anb setup
```

Run it in a repository you already have. Setup looks at which agents the repository uses and shows you every file before it writes one; `--yes` writes them without asking. It installs hooks for [Claude Code](https://code.claude.com/docs/en/overview), [Codex](https://github.com/openai/codex) and [Pi](https://github.com/earendil-works/pi), and an agent that only reads [`AGENTS.md`](https://agents.md/) gets a few lines there that tell it to run `anb context`. Setup adds to the files you have and leaves your code alone. `anb setup --remove` takes it out again and keeps your records.

## What you can do

- [Record decisions as you work](https://agent-notebook.supolka.dev/#record-decisions-as-you-work): a paragraph in `CLAUDE.md` or `AGENTS.md` names the steps of your work, and your agent records the rules and decisions they settle.
- [Get a decision when you work on its code](https://agent-notebook.supolka.dev/#get-a-decision-when-you-work-on-its-code): the first time a session works with a file, it gets the rules and decisions bound to that file.
- [Review a decision when its code changes](https://agent-notebook.supolka.dev/#review-a-decision-when-its-code-changes): `anb check` fails and names the decision until someone says whether it still holds.
- [Pick up work in another agent or on another machine](https://agent-notebook.supolka.dev/#pick-up-work-in-another-agent-or-on-another-machine): a session on a task's branch starts with the task and its last log entry.

The [Quickstart](https://agent-notebook.supolka.dev/start/quickstart/) goes through these steps in one repository, from setup to removal. The [recipes](https://agent-notebook.supolka.dev/recipes/) make the same change with a process of your own, with methods and skill packs that other people published, across several agents, and from a script that hands out the work. When you need to look something up, [Records](https://agent-notebook.supolka.dev/documentation/records/) describes the format, [Settings](https://agent-notebook.supolka.dev/documentation/settings/) every setting, and [Commands](https://agent-notebook.supolka.dev/documentation/commands/) every command.

This repository keeps its own notebook. [Change agent-notebook](https://agent-notebook.supolka.dev/contributing/change-agent-notebook/) explains the implementation and the checks a change has to pass.

By [Maksim Yaromin](https://github.com/maksimyaromin) · [MIT license](LICENSE)
