<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./apps/docs/public/brand/anb-lockup-full-dark.svg" />
    <img alt="supolka(agent-notebook)" src="./apps/docs/public/brand/anb-lockup-full-light.svg" width="340" />
  </picture>
  <br />
  Puts your team's rules and decisions in your coding agent's session when they apply.<br />
  <a href="https://agent-notebook.supolka.dev"><b>Documentation</b></a>
</p>

<p align="center">
  <a href="https://github.com/maksimyaromin/agent-notebook/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/maksimyaromin/agent-notebook/actions/workflows/ci.yml/badge.svg" /></a>
  <a href="./LICENSE"><img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-667aeb?style=flat-square" /></a>
</p>

A [Claude Code](https://code.claude.com/docs/en/overview), [Codex](https://github.com/openai/codex) or [Pi](https://github.com/earendil-works/pi) session, yours or a teammate's, starts with your team's rules for the whole repository, and the first time the agent works with a file, it gets the rules and decisions about that file. agent-notebook's command is `anb`.

- The hooks that `anb setup` installs name the records in the session when it starts and when the agent first works with a file, without the agent asking. A decision about a file the agent never works with stays in the notebook until the agent looks it up.
- You don't write the records by hand. You tell your agent once, in `CLAUDE.md` or [`AGENTS.md`](https://agents.md/), which steps of your process settle something, and it records a rule or a decision at those steps. agent-notebook writes no record by itself.
- These records, one Markdown file each in `.agent-notebook/`, are committed with the code, so every clone has the same ones. Each decision is also bound to the lines of code it's about, so `anb check` notices when someone changes those lines and fails until someone binds the decision to the new lines, edits it, supersedes it or archives it. The check calls no model and gives the same answer in a terminal, before a push and in CI.

## Install

```sh
npm install -g @supolka/agent-notebook
```

The package needs Node.js 20 or later and installs the native binary for the platform; [GitHub releases](https://github.com/maksimyaromin/agent-notebook/releases) carry the same binaries. `anb update` installs the version a repository requires.

## Set up

```sh
anb setup --yes
```

Setup creates the notebook and installs into the agents and the CI it finds in the repository: hooks, the reference skill, a short block in the agent's instructions, and a job that runs `anb check`. On a terminal, `anb setup` without options opens a wizard that shows every file before it writes one. `anb setup --remove` takes every installed part out again.

## Write a rule once

In the small webhook service the documentation uses, a request is signed over the exact bytes sent, and every failed attempt is retried except a 410, because customers' endpoints answer 404 while they deploy:

```sh
anb add rule "A request is signed over the exact bytes sent" --path src/deliver.ts --path src/sign.ts --body "Nothing serializes the payload again after signing, or every receiver rejects the signature."
anb add decision "Every failed attempt is retried except a 410" --path 'src/retry.ts#L5-L11' --body "Customers' endpoints answer 404 while they deploy, so a 404 goes back on the backoff."
anb check
```

Once these are committed, every teammate's Claude Code, Codex and Pi session gets the signing rule the first time the agent works with `src/deliver.ts` or `src/sign.ts`, and the retry decision with `src/retry.ts`. When the seven lines under the decision change, `anb check` fails and names the decision.

[Try it in one repository](https://agent-notebook.supolka.dev/start/try-it-in-one-repository/) runs these steps from setup to removal, and the [recipes](https://agent-notebook.supolka.dev/recipes/) tie the notebook to [Spec Kit](https://github.com/github/spec-kit), [Superpowers](https://github.com/obra/superpowers), [OpenSpec](https://github.com/Fission-AI/OpenSpec), [Matt Pocock's skills](https://github.com/mattpocock/skills) and a team's own method. [Records](https://agent-notebook.supolka.dev/documentation/records/) describes the format, [Settings](https://agent-notebook.supolka.dev/documentation/settings/) every setting, and [Commands](https://agent-notebook.supolka.dev/documentation/commands/) every command.

This repository keeps its own notebook. [Change agent-notebook](https://agent-notebook.supolka.dev/contributing/change-agent-notebook/) explains the implementation and the checks a change passes.

By [Maksim Yaromin](https://github.com/maksimyaromin) · [MIT license](LICENSE)
