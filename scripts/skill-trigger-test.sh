#!/usr/bin/env bash
# Whether an agent loads the reference skill on its own: a fresh headless
# Claude Code session in a throwaway repository with a notebook, once with a
# task the skill is for and once with a task it is not for. The script needs
# Claude Code signed in and spends model calls, so the gate does not run it.
#
# Usage: scripts/skill-trigger-test.sh [path to the anb binary]
set -euo pipefail
cd "$(dirname "$0")/.."

anb="${1:-$PWD/target/debug/anb}"
[ -x "$anb" ] || cargo build --quiet --locked
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

repository="$work/repository"
mkdir -p "$repository/.agent-notebook/decisions" "$repository/src"
cd "$repository"
git init --quiet
printf 'format = 2\n' > .agent-notebook/config.toml
printf 'use std::time::Duration;\n\npub const DEADLINE: Duration = Duration::from_secs(2);\n' > src/git.rs
cat > .agent-notebook/decisions/decision.git-answers-in-two-seconds.md <<'RECORD'
---
title: A git call that does not answer in two seconds is abandoned
author: Ada
created: 2026-12-03
paths:
  - src/git.rs
---
Every git subprocess runs under one deadline of two seconds.
RECORD
"$anb" skill .claude/skills/anb > /dev/null

# Prints "loaded" when the session called the Skill tool for anb, else
# "not loaded".
session() {
  claude -p "$1" --dangerously-skip-permissions --max-turns 3 \
    --output-format stream-json --verbose > "$work/session.json" 2>&1 || true
  if grep -q '"name":"Skill"' "$work/session.json" &&
     grep -q '"skill":"anb"' "$work/session.json"; then
    echo loaded
  else
    echo "not loaded"
  fi
}

for_the_skill="$(session "What has this team decided about how long a git call may take, and is that record still bound to the code?")"
not_for_the_skill="$(session "Write a function in src/math.rs that returns the sum of two integers.")"
echo "a task the skill is for: $for_the_skill"
echo "a task the skill is not for: $not_for_the_skill"
[ "$for_the_skill" = loaded ] && [ "$not_for_the_skill" = "not loaded" ]
