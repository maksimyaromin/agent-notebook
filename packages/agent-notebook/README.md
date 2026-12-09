# @supolka/agent-notebook

The `anb` command. agent-notebook keeps what a team and its agents know about a repository as Markdown files in `.agent-notebook/`, checks them against the code, and tells an agent session what they hold.

```sh
npm install -g @supolka/agent-notebook
anb setup --yes
```

`anb update` installs the version a repository requires.

This package holds the shim; the binary for your platform arrives as an optional dependency, one package per platform, and nothing runs at install time. Documentation: https://agent-notebook.supolka.dev. Source: https://github.com/maksimyaromin/agent-notebook.
