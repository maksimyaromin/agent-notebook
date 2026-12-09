#!/usr/bin/env bash
# The local gate: format, lint, tests, docs, and the renderings the binary owns.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings

if command -v cargo-nextest >/dev/null 2>&1; then
  cargo nextest run --workspace --locked
else
  cargo test --workspace --locked
fi
# nextest skips doctests, so they run on their own either way.
cargo test --workspace --locked --doc
# The Core is a library a host embeds, so a broken link in its API docs is a
# defect like any other.
# `--document-private-items` because a link is as broken for the next
# reader of this repository as for a host reading the published API.
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked --document-private-items --quiet
# The committed skill is a rendering of the binary; a rendering that no
# longer matches is a skill teaching a tool that does not exist.
# `anb skill` never removes a file, so a reference the binary no longer
# renders stays in the committed skill until this comparison finds it.
skill=$(mktemp -d)
trap 'rm -rf "$skill"' EXIT
cargo run --quiet --locked -- skill "$skill" >/dev/null
for committed in .agents/skills/anb .claude/skills/anb; do
  cargo run --quiet --locked -- skill "$committed" --check
  if ! diff -r --brief "$committed" "$skill" >/dev/null; then
    echo "$committed differs from the binary's rendering:"
    diff -r --brief "$committed" "$skill" || true
    exit 1
  fi
done
# The parts anb setup wrote for Claude Code match what this binary writes.
cargo run --quiet --locked -- setup --check
# A broken record or binding in this repository's own notebook fails the
# gate as a failing test does.
cargo run --quiet --locked -- check ${GITHUB_ACTIONS:+--output-format github}
# Two docs pages are renderings of the binary as well.
./scripts/docs-reference.sh --check
sh scripts/release/test-tags.sh
sh scripts/release/test-linux-binary.sh
