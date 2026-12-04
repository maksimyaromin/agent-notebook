#!/bin/sh
# The reference pages the binary writes: the command list and the message
# catalog come from `anb skill`, so the site cannot say what the tool does
# not do. `--check` fails when a committed page differs from the rendering.
set -eu
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cargo run --quiet --locked -- skill "$tmp" >/dev/null

# A skill reference becomes a docs page: Starlight frontmatter in front, the
# title heading dropped (the page has its own), the contents list dropped
# (the site draws one).
page() {
  printf -- '---\ntitle: %s\ndescription: %s\n---\n\n' "$2" "$3"
  awk '
    !titled && /^# / { titled = 1; next }
    /^## Contents$/ { skip = 1; next }
    skip && (/^- / || /^$/) { next }
    !begun && /^$/ { next }
    { skip = 0; begun = 1; print }
  ' "$1"
}
page "$tmp/references/commands.md" "Commands" "Every anb command with its options and one reply, rendered from the binary." > "$tmp/commands.page"
page "$tmp/references/messages.md" "Messages" "Every diagnostic and refusal anb prints, with an example and the help line that resolves it, rendered from the binary." > "$tmp/replies.page"

if [ "${1:-}" = "--check" ]; then
  status=0
  for name in commands replies; do
    if ! diff -u "docs/reference/$name.md" "$tmp/$name.page" >/dev/null 2>&1; then
      echo "docs/reference/$name.md differs from the binary's rendering; run ./scripts/docs-reference.sh"
      status=1
    fi
  done
  exit $status
fi
cp "$tmp/commands.page" docs/reference/commands.md
cp "$tmp/replies.page" docs/reference/replies.md
echo "ok: docs/reference/commands.md and docs/reference/replies.md rendered"
