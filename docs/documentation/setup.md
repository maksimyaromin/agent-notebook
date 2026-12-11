---
title: Setup
description: 'What anb setup writes into a repository, its agents and its CI, the choices it takes, how to check an installed setup and how to take it out.'
---

`anb setup` installs agent-notebook into the agents and the CI a repository already uses, so their sessions receive the repository's rules and decisions and, where the repository has CI, every pull request runs the check. It creates the notebook if there is none, and it writes hook entries into each agent's own settings, the reference skill, a short block in the agent's instructions and a CI job that runs `anb check`. On request it also adds a pre-push hook. Each part has a mark that setup recognizes as its own. Running setup again therefore rewrites those parts in place, and `anb setup --remove` takes them out while the notebook and its records stay.

## Install `anb`

```sh
npm install -g @supolka/agent-notebook
```

The npm package needs Node.js 20 or later. Its launcher starts a native binary from a platform package that npm installs beside it. There are platform packages for macOS and Linux on x64 and arm64, and for Windows on x64. No install script downloads anything. The GitHub releases of agent-notebook have the same binaries for a machine without Node.js, one archive per platform, with a `SHA256SUMS` file. The Linux binaries are linked statically, so the same binary starts on a glibc system and on a musl system. In a checkout of the source, `cargo install --path crates/anb` builds the binary.

The hook entries and the pre-push hook run `anb` by name. The `anb` that answers a session is the first one on the `PATH` of the agent's shell, so every person who runs an agent in the repository needs the binary there. [Versions](versions.md) covers `anb update` and the version a notebook requires. [Measurements](../sources/measurements.md#how-each-way-of-installing-lays-out-its-files) lists the package managers whose layouts `anb update` recognizes.

## What setup looks for

Setup reads the repository and takes what it finds:

| Found in the repository | Taken as | Replaced by |
|---|---|---|
| `.claude/` or `CLAUDE.md` | Claude Code | `--agent` |
| `.codex/` | Codex | `--agent` |
| `.pi/` | Pi | `--agent` |
| `AGENTS.md`, and none of the three above | an agent that reads `AGENTS.md` | `--agent` |
| `.github/workflows/` | the check in GitHub Actions | `--ci` |
| `.gitlab-ci.yml` | the check in GitLab CI | `--ci` |

The two CI rows apply when setup creates the notebook. Once `config.toml` exists, setup keeps the CI jobs already installed and writes a new one only for a forge `--ci` names, so a job someone took out stays out. An option replaces what was found for its own part and leaves the rest alone. The webhook service already has a notebook and no agent files, so setup finds nothing and says which options name the missing parts:

<!-- fixture: webhook-delivery -->

<!-- output -->
```text
$ anb setup --yes
       Found no agent and no CI; `--agent` and `--ci` name them
   Unchanged .agent-notebook/config.toml
   Unchanged .agent-notebook/.gitignore
$ anb setup --agent claude-code --ci github
   Unchanged .agent-notebook/config.toml
   Unchanged .agent-notebook/.gitignore
       Wrote .claude/settings.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .claude/skills/anb/
       Wrote CLAUDE.md
             the agent-notebook block
       Wrote .github/workflows/agent-notebook.yml
```

`Unchanged` marks a file that already holds what setup would write. Here those are the notebook's two files, which an earlier setup wrote.

## What setup writes

A hook entry runs `anb hook --agent <agent>`. Setup writes one only for a moment that the team's settings switch on, meaning `config.toml` together with the files its `extends` names. With `delivery.prompt = true` in those settings, a `UserPromptSubmit` entry joins the two shown below. At `--level session` only `SessionStart` is written. [What a session receives](what-a-session-receives.md#three-moments) says what each entry prints. Setup edits a settings file as text, so the file's other hooks, its keys, their order and its layout stay as they were. Codex and Pi share one skill directory and one block in `AGENTS.md`. [Reference skill](reference-skill.md) describes the skill.

For the notebook and the check:

| File | When | What it holds |
|---|---|---|
| `.agent-notebook/config.toml` | always; created when missing | `format = 2` and `min-version`, which setup raises to its own version when the file names an older one ([Versions](versions.md#which-anb-may-write-a-notebook)) |
| `.agent-notebook/.gitignore` | created when missing | `local/`, so one machine's settings, records and session state stay out of git |
| `.github/workflows/agent-notebook.yml` | `.github/workflows/` found when setup creates the notebook, the job already installed, or `--ci github` | a job that fetches every commit and runs `anb check` on each pull request with the version of `anb` that wrote it ([Check](check.md#in-ci)) |
| `.gitlab/agent-notebook.yml` | `.gitlab-ci.yml` found when setup creates the notebook, the job already installed, or `--ci gitlab` | the same job for GitLab CI; setup prints the `include` line to add to `.gitlab-ci.yml` |
| `.git/hooks/pre-push` | `--git-hook` | `exec anb check`, in this clone only; git does not commit it |

Each agent below gets the same three parts in its own places: what runs `anb hook`, the reference skill and the instruction block.

### [Claude Code](https://code.claude.com/docs/en/overview)

- What runs `anb hook`: entries in `.claude/settings.json`: `SessionStart`, and `PreToolUse` for `Read`, `Edit`, `Write`, `Grep`, `Bash` and `PowerShell`
- Reference skill: `.claude/skills/anb/`
- Instruction block: `CLAUDE.md`

### [Codex](https://github.com/openai/codex)

- What runs `anb hook`: entries in `.codex/hooks.json`: `SessionStart`, and `PreToolUse` for `apply_patch` and `Bash`
- Reference skill: `.agents/skills/anb/`
- Instruction block: `AGENTS.md`

### [Pi](https://github.com/earendil-works/pi)

- What runs `anb hook`: `.pi/extensions/agent-notebook.ts`, an extension that passes Pi's events to `anb hook`
- Reference skill: `.agents/skills/anb/`
- Instruction block: `AGENTS.md`

### An agent that reads [`AGENTS.md`](https://agents.md/)

- What runs `anb hook`: nothing
- Reference skill: none
- Instruction block: `AGENTS.md`

## Instruction block

The block is the part of the setup that every session reads, in every agent, whether or not a hook ran:

<!-- output -->
```text
$ cat CLAUDE.md
<!-- agent-notebook:begin -->
This repository keeps what the team knows in `.agent-notebook/`, one Markdown file per record: `rules/`, `decisions/`, `notes/` and `tasks/`. `archive/` holds records that have ended.
Before you decide how something should work, look for a record: `anb list <text>` searches names and titles, and the files are plain Markdown.
If no line beginning `agent-notebook:` was printed when this session started, run `anb context` now, and run `anb context <path>` before you change a file.
`anb --help` lists the commands.
<!-- agent-notebook:end -->
```

In a file that already has text, setup adds the block after that text and later rewrites only what lies between the two markers. Where the repository has `AGENTS.md` and no `CLAUDE.md`, or a `CLAUDE.md` that imports `AGENTS.md`, the Claude Code block goes into `AGENTS.md` and setup writes no `CLAUDE.md`: a `CLAUDE.md` beside your `AGENTS.md` would hide `AGENTS.md` from Claude Code. Setup then reports `CLAUDE.md` as unchanged, with the note `it imports AGENTS.md`.

## Choices

### Wizard and `--yes`

On a terminal, `anb setup` with no option opens a wizard. It shows what it found and asks three questions: which agents receive the notebook, what a session receives (session start and first touch, or session start alone), and where the check runs (GitHub Actions, GitLab CI, a pre-push hook in this clone). Each question opens with the answer `--yes` would take already selected. The wizard then lists every file the setup changes and writes nothing until the person confirms. At the end it prints the command that installs the same setup without questions. A cancelled wizard writes nothing and exits with 2. `anb setup --yes` installs what was found without asking, and so does `anb setup` run where no terminal is attached.

### Options

| Option | What it changes |
|---|---|
| `--agent <agent>` | installs for this agent in place of those found; given once per agent; `none` installs into no agent. Parts an earlier setup installed for another agent stay until `--remove` |
| `--level session`, `--level full` | `session` writes `delivery.first-touch = false`, `full` removes it; the hook entries follow the setting |
| `--rules list`, `native`, `off` | writes `delivery.rules`; `native` also writes links (see below), and `list` or `off` removes them |
| `--ci github`, `gitlab`, `none` | runs the check in this forge in place of the one found; a job written earlier stays until `--remove` |
| `--git-hook` | writes the pre-push hook of this clone |
| `--extends <file>` | adds a settings file to `extends`; setup refuses a file that is missing or does not parse ([Settings](settings.md#extended-files)) |
| `--global` | creates the global notebook in the home directory; with `--rules`, writes or removes the link through which Claude Code loads its rules in every project ([Personal and global notebooks](personal-and-global-notebooks.md#global-notebook)) |
| `--claude-config-dir <DIR>` | with `--global`: Claude Code's configuration directory, when it is not `~/.claude`; recorded for every later setup ([Settings](settings.md#claude-codes-configuration-directory)) |

[Commands](commands.md) gives the syntax of each option.

### Rules loaded by Claude Code

With `--rules native`, setup writes two links in `.claude/rules/`. `agent-notebook` points to the notebook's `rules/` and `agent-notebook-local` to its `local/rules/`. Both use a path relative to the link, so they work in every clone. A line in `.git/info/exclude` keeps the personal link out of git. A third link, in Claude Code's configuration directory, points to the global notebook's rules. Setup writes it only when that directory holds the `.claude.json` Claude Code creates at its first session. Otherwise setup skips the link and prints why. Setup refuses `--rules native` when Claude Code is neither named nor installed, and in a clone whose git makes no links. [What a session receives](what-a-session-receives.md#rules-as-a-list-as-files-or-off) says what a session then gets.

## A second agent

Setup for another agent adds that agent's parts and leaves the first agent's alone:

<!-- output -->
```text
$ anb setup --agent codex
       Found .github/workflows/agent-notebook.yml
   Unchanged .agent-notebook/config.toml
   Unchanged .agent-notebook/.gitignore
       Wrote .codex/hooks.json
             2 hook entries: SessionStart, PreToolUse
       Wrote .agents/skills/anb/
       Wrote AGENTS.md
             the agent-notebook block
   Unchanged .github/workflows/agent-notebook.yml
```

From now on, `anb setup` with no option finds both agents and keeps both up to date. The repository's setup is recorded only in the agents' own files: no setting names an agent.

## Check an installed setup

`anb setup --check` lists what setup would write and writes nothing. It exits with 1 when a part setup installed differs from what this `anb` writes. That happens after someone edits inside the block, for example, or when a teammate's clone holds the parts of another version:

<!-- run: sed 's/searches names/finds names/' CLAUDE.md > c && mv c CLAUDE.md -->

<!-- output -->
```text
$ anb setup --check; echo "exit $?"
       Found .claude/, .codex/, .github/workflows/agent-notebook.yml
   Unchanged .agent-notebook/config.toml
   Unchanged .agent-notebook/.gitignore
   Unchanged .claude/settings.json
   Unchanged .claude/skills/anb/
     Writing CLAUDE.md
             the agent-notebook block
   Unchanged .codex/hooks.json
   Unchanged .agents/skills/anb/
   Unchanged AGENTS.md
   Unchanged .github/workflows/agent-notebook.yml
warning: --check: nothing was written
error[setup-differs]: CLAUDE.md differs from what anb setup writes
 |
 = help: run `anb setup`
exit 1
$ anb setup
       Found .claude/, .codex/, .github/workflows/agent-notebook.yml
   Unchanged .agent-notebook/config.toml
   Unchanged .agent-notebook/.gitignore
   Unchanged .claude/settings.json
   Unchanged .claude/skills/anb/
       Wrote CLAUDE.md
             the agent-notebook block
   Unchanged .codex/hooks.json
   Unchanged .agents/skills/anb/
   Unchanged AGENTS.md
   Unchanged .github/workflows/agent-notebook.yml
```

A missing part, such as an agent nobody set up, doesn't count as a difference. When the notebook's `min-version` names a newer `anb` than the one running, `anb setup --check` refuses with `version-too-old` and exits with 2, as every command that writes the notebook does ([Versions](versions.md#what-an-older-anb-does)).

## What setup refuses

Setup works out every change before it writes, so a refused setup leaves every file as it was. It refuses when something it did not write stands where its part goes: a pre-push hook, a link, a skill directory without the `managed-by: anb` mark, or a settings file that is not JSON or whose hooks are not in the shape the agent documents. Each refusal prints the line to add by hand. It also refuses a block marker with no end marker, `--rules native` without Claude Code or in a clone without links, a configuration directory that is not Claude Code's, and a notebook of another format. It refuses `--git-hook` where the project is not in a git repository ([no-repository](messages.md#no-repository)), since the pre-push hook goes into the clone's git directory. Where git fails in the project's repository, every form of setup refuses with [git-failed](messages.md#git-failed), `--check` and `--remove` included. In each case nothing is written. [Messages](messages.md#not-managed) gives each refusal with its repair.

## Take setup out

<!-- output -->
```text
$ anb setup --remove --agent codex
     Removed .codex/hooks.json
             it held only anb's 2 hook entries: SessionStart, PreToolUse
     Removed AGENTS.md
     Removed .agents/skills/anb/
        Kept .agent-notebook/
$ anb setup --remove
     Removed .claude/settings.json
             it held only anb's 2 hook entries: SessionStart, PreToolUse
     Removed CLAUDE.md
     Removed .claude/skills/anb/
     Removed .github/workflows/agent-notebook.yml
        Kept .agent-notebook/
```

`--remove --agent <agent>` takes out the parts of the agents it names. A block or a skill they share with an agent that is still installed stays. `--remove` alone takes out every part setup installed: hook entries, blocks, skills, the links of `--rules native` and their line in `.git/info/exclude`, the CI jobs and the pre-push hook. Setup removes a file that held only its own part, as it did here with the two hook files, `CLAUDE.md` and `AGENTS.md`, and in any other file it takes out only its own part. From `.git/info/exclude` it takes out only its line, and the file stays. A directory the removal leaves empty goes too, up to the repository root, so here `.codex/`, `.agents/`, `.claude/` and `.github/` are gone. The notebook stays, `config.toml` with its settings included. The link to the global notebook's rules also stays, because every project on the machine loads it, and the reply names `anb setup --global --remove`, which removes it. Deleting `.agent-notebook/` removes the notebook.

## An agent setup has no adapter for

`--agent` accepts `claude-code`, `codex`, `pi`, `agents-md` and `none`. Any other coding agent gets the notebook from one hook entry or from the block in `AGENTS.md`. An agent that can run a shell command from a hook and give its output to the model takes one entry, written by hand, that runs `anb context` and gives it the session-start text; setup with `--agent none` then writes only the notebook. [Bring any other agent](../recipes/bring-any-other-agent.md#add-one-hook-entry) writes that entry for Qwen Code. For an agent without such hooks, `--agent agents-md` writes the block alone, and the block asks the agent to run `anb context` itself; [Let a script hand out work](../recipes/let-a-script-hand-out-work.md#set-it-up) sets up OpenCode that way.
