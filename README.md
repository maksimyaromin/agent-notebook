<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./apps/docs/public/brand/anb-lockup-full-dark.svg" />
    <img alt="supolka(agent-notebook)" src="./apps/docs/public/brand/anb-lockup-full-light.svg" width="340" />
  </picture>
  <br />
  Working memory for projects built with coding agents.<br />
  <a href="https://agent-notebook.supolka.dev"><b>Documentation</b></a>
</p>

<p align="center">
  <a href="https://github.com/maksimyaromin/agent-notebook/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/maksimyaromin/agent-notebook/actions/workflows/ci.yml/badge.svg" /></a>
  <a href="./LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-667aeb?style=flat-square" /></a>
</p>

agent-notebook keeps what a team and its agents know about a repository as Markdown files in `.agent-notebook/`, one record per file, committed with the code. The command is `anb`.

- It writes records in one open format: tasks, rules, decisions and notes, each with a readable name, the built-in fields and the fields a team declares.
- It checks records against the code. A decision can be bound to lines of a file, and the binding carries a checksum of those lines. `anb check` reports a binding whose code moved, changed or was deleted, and it fails CI like a test. It uses no model and no network.
- It tells an agent session what the notebook holds. `anb context` prints the current task and the rules when a session starts, the records bound to a file before the agent changes it, and the records whose names match a message. The hooks and the Pi extension that `anb setup` installs print the same texts in Claude Code, Codex and Pi.

## Install

```sh
npm install -g @supolka/agent-notebook
```

The package needs Node.js 20 or later and installs the native binary for the platform; [GitHub releases](https://github.com/maksimyaromin/agent-notebook/releases) carry the same binaries. `anb update` installs the version a repository requires.

## Set up

```sh
anb setup --yes
```

Setup creates the notebook and installs into the agents and the CI it finds in the repository: hooks, the reference skill, a short block in the agent's instructions, and a job that runs `anb check`. On a terminal, `anb setup` without options opens a wizard that shows every file before it writes one. `anb setup --remove` takes every installed part out again. [Try it in one repository](https://agent-notebook.supolka.dev/start/try-it-in-one-repository/) runs the default setup from start to finish.

## Records

```sh
anb add rule "Prices are integers in cents"
anb add decision "Discounts apply to the cart total" --path 'src/cart.js#L1-L8'
anb check
```

A record is a file anyone can read and edit; `anb check` validates the result. [Records](https://agent-notebook.supolka.dev/documentation/records/) describes the format, [Settings](https://agent-notebook.supolka.dev/documentation/settings/) every setting, and [Commands](https://agent-notebook.supolka.dev/documentation/commands/) every command.

This repository keeps its own notebook. [Change agent-notebook](https://agent-notebook.supolka.dev/contributing/change-agent-notebook/) explains the implementation and the checks a change passes.

By [Maksim Yaromin](https://github.com/maksimyaromin) · [MIT license](LICENSE)
