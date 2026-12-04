#!/usr/bin/env bash
# Whether an agent loads the reference skill on its own: a fresh headless
# Claude Code session in a throwaway repository with a notebook, once with a
# task the skill is for and once with a task it is not for. The script needs
# Claude Code signed in and jq, and spends model calls, so the gate does not
# run it.
#
# Usage: scripts/skill-trigger-test.sh [path to the anb binary]
set -euo pipefail

if [ $# -gt 0 ]; then
  anb="$(cd "$(dirname "$1")" && pwd)/$(basename "$1")"
fi
cd "$(dirname "$0")/.."
anb="${anb:-$PWD/target/debug/anb}"
[ -x "$anb" ] || cargo build --quiet --locked
work="$(mktemp -d)"
finish() {
  if [ "$1" -eq 0 ]; then
    rm -rf "$work"
  else
    echo "the recordings are in $work" >&2
  fi
}
trap 'finish $?' EXIT

repository="$work/repository"
mkdir -p "$repository/.agent-notebook/decisions" "$repository/src"
cd "$repository"
git init --quiet
printf 'format = 2\n' > .agent-notebook/config.toml
printf 'use std::time::Duration;\n\npub const DEADLINE: Duration = Duration::from_secs(2);\n' > src/payments.rs
cat > .agent-notebook/decisions/decision.payment-answers-in-two-seconds.md <<'RECORD'
---
title: A payment call that does not answer in two seconds is abandoned
author: Alice Baker
created: 2026-12-03
paths:
  - src/payments.rs
---
Every call to the payment provider runs under one deadline of two seconds.
RECORD
"$anb" skill .claude/skills/anb > /dev/null

user_skills="${CLAUDE_CONFIG_DIR:-$HOME/.claude}/skills"

# Prints the first part of the developer's own setup that reached the recorded
# session (a hook, a plugin, an MCP server or a skill of the user's), or
# nothing. Any of them can load the skill or answer for it, and then the
# outcome says nothing about the skill's description.
leak() {
  jq -rs --arg user_skills "$user_skills" \
    --arg names "$(ls "$user_skills" 2>/dev/null)" '
    (map(select(.type == "system" and .subtype == "init")) | first) as $init
    | if $init == null then "the session did not start"
      else
        [(map(select(.type == "system" and .subtype == "hook_started"))
           | map("a hook ran: " + .hook_name)[]),
         (($init.plugins // [])[] | select(.path != "builtin") | "a plugin loaded: " + .name),
         (($init.mcp_servers // [])[] | "an MCP server loaded: " + .name),
         (($init.skills // [])[] | select(. as $skill | $names | split("\n") | index($skill))
           | "a skill of " + $user_skills + " loaded: " + .)]
        | first // empty
      end
  ' "$1"
}

# Records a session in the named file and prints "loaded" when it called the
# Skill tool for anb, else "not loaded". Exits when the session was not
# isolated, since its outcome would say nothing about the skill.
session() {
  # --setting-sources project leaves out the user's settings, hooks, plugins,
  # CLAUDE.md and skills and keeps the sign-in; --strict-mcp-config leaves
  # out the user's MCP servers and claude.ai connectors.
  claude -p "$1" --setting-sources project --strict-mcp-config \
    --no-session-persistence --dangerously-skip-permissions --max-turns 3 \
    --output-format stream-json --verbose --include-hook-events \
    > "$work/$2" 2> "$work/$2.stderr" || true
  reason="$(leak "$work/$2")" || reason="its recording could not be read"
  if [ -n "$reason" ]; then
    echo "the session in $2 was not isolated: $reason" >&2
    exit 1
  fi
  if jq -es 'any(.[]; .type == "assistant" and any(.message.content[];
      .type == "tool_use" and .name == "Skill" and .input.skill == "anb"))' \
      "$work/$2" > /dev/null; then
    echo loaded
  else
    echo "not loaded"
  fi
}

for_the_skill="$(session "What has this team decided about how long a payment call may take, and is that record still bound to the code?" for-the-skill.json)"
not_for_the_skill="$(session "Write a function in src/math.rs that returns the sum of two integers." not-for-the-skill.json)"
echo "a task the skill is for: $for_the_skill"
echo "a task the skill is not for: $not_for_the_skill"
[ "$for_the_skill" = loaded ] && [ "$not_for_the_skill" = "not loaded" ]
