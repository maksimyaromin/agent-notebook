#!/usr/bin/env bash
# Records what a real agent's harness hands to its hooks, for the facts the
# vendors' pages leave open. It makes a throwaway repository with a small
# notebook, installs anb with anb setup, adds hooks that write every event
# they receive to a file, runs the agent headless through one fixed session
# (read a file, change files, compact, clear) and copies the events into
# crates/anb/tests/fixtures/harness/<agent>/, where the adapter tests replay
# them. It needs the agent installed and signed in, jq and perl, and spends
# model calls, so the gate does not run it.
#
# Usage: scripts/harness-facts.sh claude-code|codex|pi [path to the anb binary]
# HARNESS_FACTS_SHORT=1 runs one short session to try the script out, and
# HARNESS_FACTS_KEEP=1 keeps the throwaway directory with the transcripts.
set -euo pipefail

agent="${1:-}"
case "$agent" in
  claude-code | codex | pi) ;;
  *)
    echo "usage: $0 claude-code|codex|pi [path to the anb binary]" >&2
    exit 2
    ;;
esac
if [ $# -gt 1 ]; then
  anb="$(cd "$(dirname "$2")" && pwd)/$(basename "$2")"
fi
cd "$(dirname "$0")/.."
fixtures="$PWD/crates/anb/tests/fixtures/harness/$agent"
anb="${anb:-$PWD/target/debug/anb}"
[ -x "$anb" ] || cargo build --quiet --locked

work="$(cd "$(mktemp -d)" && pwd -P)"
finish() {
  if [ "$1" -eq 0 ] && [ -z "${HARNESS_FACTS_KEEP:-}" ]; then
    rm -rf "$work"
  else
    echo "the recordings are in $work" >&2
  fi
}
trap 'finish $?' EXIT

repository="$work/repository"
events="$work/events"
mkdir -p "$work/bin" "$work/home" "$events" "$repository"
# The hooks anb setup writes run the anb on the path, which must be this one.
ln -s "$anb" "$work/bin/anb"
export PATH="$work/bin:$PATH"

commit() {
  git add --all
  git -c user.name="Alice Baker" -c user.email=alice@example.com commit --quiet -m "$1"
}

record() {
  {
    printf -- '---\ntitle: %s\nauthor: Alice Baker\ncreated: 2026-12-04\n' "$2"
    [ -z "${4:-}" ] || printf '%s\n' "$4"
    printf -- '---\n%s\n' "$3"
  } > "$1"
}

# A notebook of an invented shop: two rules, a decision bound to the cart and
# a rule of the developer's own under local/, which git ignores.
make_repository() {
  cd "$repository"
  git init --quiet
  mkdir -p .agent-notebook/rules .agent-notebook/decisions .agent-notebook/local/rules src
  printf 'format = 2\n' > .agent-notebook/config.toml
  printf 'export const MAX_ITEMS = 50;\n\nexport function canAdd(count: number): boolean {\n  return count < MAX_ITEMS;\n}\n' > src/cart.ts
  printf 'export const ORDER_PREFIX = "ORD";\n' > src/orders.ts
  printf 'export const LEGACY_CHECKOUT = true;\n' > src/legacy.ts
  record .agent-notebook/rules/decision.prices-are-integers-in-cents.md \
    "Prices are integers in cents" "A price never travels as a float."
  record .agent-notebook/rules/decision.orders-are-never-deleted.md \
    "Orders are never deleted" "An order that ends is cancelled, so that its payments stay explained."
  record .agent-notebook/local/rules/decision.run-the-cart-tests-before-a-commit.md \
    "Run the cart tests before a commit" "The cart tests take two seconds."
  record .agent-notebook/decisions/decision.a-cart-holds-fifty-items.md \
    "A cart holds at most fifty items" "The payment provider refuses longer orders." "paths:
  - src/cart.ts"
  # Run with the throwaway home directory, so that a link setup makes for
  # the global notebook never lands in the developer's own.
  HOME="$work/home" anb setup --agent "$agent" --ci none "$@" > "$work/setup.txt"
  commit "A shop"
}

# The command every recording hook runs: it writes the event on standard
# input to a file named by the time it arrived, and beside it the names of
# the variables the harness gave the hook, with the values of the two that
# name a session or a file for the session's environment.
cat > "$work/record" <<RECORD
#!/usr/bin/env bash
name="\$(perl -MTime::HiRes=time -e 'printf "%.6f", time')-\$\$"
cat > "$events/\$name.json"
{
  env | grep -oE '^(CLAUDE|CODEX|ANB)[A-Z_]*=' | sort
  printf 'CLAUDE_ENV_FILE=%s\nCODEX_THREAD_ID=%s\n' "\${CLAUDE_ENV_FILE-}" "\${CODEX_THREAD_ID-}"
} > "$events/\$name.env"
RECORD

# A hook that adds a text of exactly the given number of characters, all of
# them the given character but for a mark at each end, and a line meant for
# the person.
cat > "$work/say" <<'SAY'
#!/usr/bin/env bash
event="$1" length="$2" character="${3:-.}"
cat > /dev/null
text="$(perl -CSA -e 'my ($n, $c) = @ARGV; my $head = "BEGIN-$n"; my $tail = "END-$n"; print $head, $c x ($n - length($head) - length($tail)), $tail' "$length" "$character")"
jq -cn --arg event "$event" --arg text "$text" \
  '{systemMessage: ("harness-facts: a line for the person at " + $event), hookSpecificOutput: {hookEventName: $event, additionalContext: $text}}'
SAY
chmod +x "$work/record" "$work/say"

# Adds one hook entry to the JSON file of hooks at $1: event $2, matcher $3
# (empty for none), command $4.
add_hook() {
  local entry
  entry="$(jq -cn --arg matcher "$3" --arg command "$4" \
    '{hooks: [{type: "command", command: $command}]} + (if $matcher == "" then {} else {matcher: $matcher} end)')"
  jq --arg event "$2" --argjson entry "$entry" '.hooks[$event] += [$entry]' "$1" > "$1.new"
  mv "$1.new" "$1"
}

# Runs Claude Code in directory $1 on the user messages $3..., one after the
# other, and writes its stream to $work/$2. A message goes in once Claude Code
# has answered the one before: one written while a turn runs reaches the
# model inside that turn. --setting-sources project leaves out the user's
# settings, hooks, plugins, CLAUDE.md and rules and keeps the sign-in;
# --strict-mcp-config leaves out the user's MCP servers.
claude_session() {
  local directory="$1" recording="$2" input="$work/$2.in" sent=0 claude waited
  shift 2
  mkfifo "$input"
  (cd "$directory" && exec claude -p --input-format stream-json --output-format stream-json \
    --verbose --include-hook-events --setting-sources project --strict-mcp-config \
    --no-session-persistence --dangerously-skip-permissions --model haiku --max-turns 8) \
    < "$input" > "$work/$recording" 2> "$work/$recording.stderr" &
  claude=$!
  exec 3> "$input"
  for text in "$@"; do
    jq -cn --arg text "$text" '{type: "user", message: {role: "user", content: $text}}' >&3
    sent=$((sent + 1))
    waited=0
    until [ "$(grep -c '"type":"result"' "$work/$recording")" -ge "$sent" ]; do
      kill -0 "$claude" 2> /dev/null && [ "$waited" -lt 300 ] || break
      sleep 1
      waited=$((waited + 1))
    done
  done
  exec 3>&-
  # Claude Code 2.1.336 can stay running after its input has ended, so it
  # gets ten seconds after its last answer and is then stopped.
  waited=0
  while kill -0 "$claude" 2> /dev/null && [ "$waited" -lt 10 ]; do
    sleep 1
    waited=$((waited + 1))
  done
  kill "$claude" 2> /dev/null || true
  wait "$claude" 2> /dev/null || true
}

# Prints the first part of the developer's own setup that reached the
# recorded Claude Code session $1, or nothing: a plugin or MCP server of the
# user's, or an instruction file outside the project.
claude_leak() {
  jq -rs '
    (map(select(.type == "system" and .subtype == "init")) | first) as $init
    | if $init == null then "the session did not start"
      else
        [(($init.plugins // [])[] | select(.path != "builtin") | "a plugin loaded: " + .name),
         (($init.mcp_servers // [])[] | "an MCP server loaded: " + .name)]
        | first // empty
      end
  ' "$work/$1"
  cat "$events"/*.json | jq -r 'select(.hook_event_name == "InstructionsLoaded"
      and .memory_type != "Project" and .memory_type != "Local")
    | "an instruction file of the user loaded: " + .file_path' | head -1
}

run_claude_code() {
  make_repository --rules native
  for event in SessionStart UserPromptSubmit PreToolUse InstructionsLoaded PreCompact PostCompact; do
    add_hook .claude/settings.json "$event" "" "$work/record"
  done
  add_hook .claude/settings.json UserPromptSubmit "" "$work/say UserPromptSubmit 10001"
  add_hook .claude/settings.json SessionStart "" "$work/say SessionStart 100"
  commit "Recording hooks"
  if [ -n "${HARNESS_FACTS_SHORT:-}" ]; then
    claude_session "$repository" session.json "Read src/cart.ts and reply with its first line."
  else
    claude_session "$repository" session.json \
      "Read src/cart.ts and reply with its first line. Then answer two questions about the text a hook added to this message: does it end with END-10001, and does a file path stand in place of part of it? Quote the path if there is one." \
      "With the Edit tool, change MAX_ITEMS in src/cart.ts from 50 to 60. With the Write tool, create src/coupon.ts holding the one line: export const COUPON_PREFIX = \"SHOP\"; Then run the shell command: printenv ANB_SESSION ANB_AGENT" \
      "/compact" \
      "/clear" \
      "Some instruction files were loaded into this conversation from .claude/rules/. For each, quote word for word the line that stands above its contents, then its title."
    # The developer's own rule directory gone, so that its link points at
    # nothing.
    rm -rf .agent-notebook/local/rules
    claude_session "$repository" missing-target.json "Reply with the word OK."
    claude_session "$repository/src" subdirectory.json \
      "Name, by path, every instruction file from .claude/rules/ that you were given, and quote the line above each."
  fi
  for recording in session.json missing-target.json subdirectory.json; do
    [ -f "$work/$recording" ] || continue
    reason="$(claude_leak "$recording")"
    if [ -n "$reason" ]; then
      echo "the session in $recording was not isolated: $reason" >&2
      exit 1
    fi
  done
  version="$(claude --version | sed 's/ .*//')"
}

# Runs Codex in directory $1 on the prompt $3 and writes its event stream to
# $work/$2; further arguments go to codex exec. --ignore-user-config leaves
# out ~/.codex/config.toml, with the developer's MCP servers, plugins and
# profiles, and keeps the sign-in; --ephemeral writes no session file. The
# skills of the plugins Codex bundles, cached under ~/.codex/plugins, still
# reach the session.
# Codex reads a project's .codex/hooks.json only once the developer has
# trusted the project, which it records in ~/.codex/config.toml, so the
# entries of that file reach this run as hooks of the command line instead.
codex_session() {
  local directory="$1" recording="$2" prompt="$3" hooks
  shift 3
  hooks="$(jq -r '
    def toml: if type == "object" then "{" + (to_entries | map((.key | tojson) + " = " + (.value | toml)) | join(", ")) + "}"
      elif type == "array" then "[" + (map(toml) | join(", ")) + "]"
      else tojson end;
    .hooks | toml' "$repository/.codex/hooks.json")"
  TMPDIR="$work/tmp" codex exec --ignore-user-config --ignore-rules --ephemeral --json \
    --sandbox workspace-write -c "hooks=$hooks" -C "$directory" "$@" "$prompt" \
    < /dev/null > "$work/$recording" 2> "$work/$recording.stderr" || true
}

run_codex() {
  make_repository
  for event in SessionStart UserPromptSubmit PreToolUse PostToolUse PreCompact PostCompact; do
    add_hook .codex/hooks.json "$event" "" "$work/record"
  done
  # Codex estimates a token as four bytes of UTF-8. A text of 10,000
  # one-byte characters is 2,500 tokens by that estimate and one of 10,001 is
  # more. The two texts of four-byte characters, but for their one-byte marks,
  # tell a cut by bytes from a cut by characters.
  add_hook .codex/hooks.json UserPromptSubmit "" "$work/say UserPromptSubmit 10000"
  add_hook .codex/hooks.json UserPromptSubmit "" "$work/say UserPromptSubmit 10001"
  add_hook .codex/hooks.json UserPromptSubmit "" "$work/say UserPromptSubmit 2500 🛒"
  add_hook .codex/hooks.json UserPromptSubmit "" "$work/say UserPromptSubmit 2501 🛒"
  commit "Recording hooks"
  mkdir -p "$work/tmp"
  if [ -n "${HARNESS_FACTS_SHORT:-}" ]; then
    # Without --dangerously-bypass-hook-trust: what Codex does with hooks
    # nobody has reviewed.
    codex_session "$repository" session.json "Reply with the word OK."
  else
    codex_session "$repository" session.json \
      "Do these steps in order. 1. Show the first line of src/cart.ts. 2. With one apply_patch call, add src/coupon.ts holding: export const COUPON_PREFIX = \"SHOP\"; change MAX_ITEMS in src/cart.ts from 50 to 60; move src/orders.ts to src/orders/index.ts; and delete src/legacy.ts. 3. Run the shell command: printenv CODEX_THREAD_ID ANB_SESSION. 4. Four hooks added texts to this message, each beginning BEGIN-<n> and meant to end END-<n>. For each n, say whether you see its END mark, and quote any file path that stands in place of a text." \
      --dangerously-bypass-hook-trust -c model_auto_compact_token_limit=20000
    codex_session "$repository/src" subdirectory.json \
      "List by name every skill you can use in this session, and nothing else." \
      --dangerously-bypass-hook-trust
  fi
  find "$work/tmp" -path '*hook_outputs*' -type f -exec wc -c {} + > "$work/spilled.txt" 2> /dev/null || true
  version="$(codex --version | sed 's/.* //')"
}

# This branch has not run yet: it follows Pi's documented command line and
# extension API, and may need changes on its first run.
run_pi() {
  make_repository
  mkdir -p .pi/extensions
  cat > .pi/extensions/recorder.ts <<RECORDER
import { appendFileSync } from "node:fs";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";

export default function (pi: ExtensionAPI) {
  for (const name of ["session_start", "session_compact", "before_agent_start", "tool_call", "tool_result"]) {
    pi.on(name as never, async (event: object, ctx: { sessionManager: { getSessionId(): string } }) => {
      const file = "$events/" + process.hrtime.bigint().toString() + ".json";
      appendFileSync(file, JSON.stringify({ pi_event: name, session: ctx.sessionManager.getSessionId(), event }));
    });
  }
}
RECORDER
  commit "Recording extension"
  (cd "$repository" && pi --print --mode json --approve --no-session --no-mcp \
    "Read src/cart.ts, then change MAX_ITEMS from 50 to 60, then create src/coupon.ts holding: export const COUPON_PREFIX = \"SHOP\"; then run /compact.") \
    > "$work/session.json" 2> "$work/session.json.stderr" || true
  version="$(pi --version)"
}

"run_${agent//-/_}"

# The fixture name of a recorded event: its event in kebab case and what
# varies within the event (the source, the tool, the reason of a load).
fixture_name() {
  jq -r '
    def kebab: gsub("(?<a>[a-z])(?<b>[A-Z])"; "\(.a)-\(.b)") | ascii_downcase | gsub("_"; "-");
    if .pi_event then ([.pi_event | kebab] + [(.event.reason // .event.toolName // empty) | kebab]) | join("-")
    else
      [(.hook_event_name | kebab),
       ((.source // .tool_name // .load_reason // .trigger // empty) | kebab)] | join("-")
    end' "$1"
}

# Paths of this machine become those of the documented examples: the
# repository /home/user/my-project, the home directory /home/user.
anonymized() {
  local slug
  slug="$(printf '%s' "$repository" | tr '/.' '--')"
  sed -e "s#$repository#/home/user/my-project#g" -e "s#$slug#-home-user-my-project#g" \
    -e "s#$work#/tmp/harness-facts#g" -e "s#$HOME#/home/user#g" -e "s#$USER#user#g" "$1"
}

mkdir -p "$fixtures"
recorded=()
for event in "$events"/*.json; do
  [ -e "$event" ] || continue
  name="$(fixture_name "$event")"
  case " ${recorded[*]-} " in *" $name "*) continue ;; esac
  # No adapter reads the model, and a recording names none.
  anonymized "$event" | jq 'if has("model") then .model = "model" else . end' > "$fixtures/$name.json"
  recorded+=("$name")
done
{
  printf 'Recorded by scripts/harness-facts.sh from %s %s on %s:\n\n' "$agent" "$version" "$(date +%F)"
  for name in "${recorded[@]-}"; do printf -- '- %s.json\n' "$name"; done
} > "$fixtures/recording.md"

echo "recorded ${#recorded[@]} events of $agent $version into $fixtures"
echo "the largest events, in bytes:"
wc -c "$events"/*.json | sort -rn | sed -n '2,6p'
