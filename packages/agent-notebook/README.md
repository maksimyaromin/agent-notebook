# @supolka/agent-notebook

This package installs `anb`, the command of agent-notebook. agent-notebook keeps what you and your agents know about a repository as Markdown files under `.agent-notebook/`: rules, decisions, tasks and notes. Your coding agents write them, every session gets the ones that apply to it, and a check fails when code changes under a decision.

```sh
npm install -g @supolka/agent-notebook
anb setup --yes
```

`anb update` installs the version a repository requires.

The package itself is a small launcher. The binary for your platform comes as an optional dependency, one package per platform, and nothing runs at install time.

Documentation: https://agent-notebook.supolka.dev. Source: https://github.com/maksimyaromin/agent-notebook.
