#!/bin/sh
# The pages the binary writes. The command list and the message catalog come
# from `anb skill`, and an output block in any page is the binary's own
# output on a fixture repository, so the site cannot say what the tool does
# not do.
# `--check` fails when a committed page differs from the rendering.
set -eu
cd "$(dirname "$0")/.."
root=$(pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cargo build --quiet --locked
target=$(cargo metadata --format-version 1 --no-deps | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')
mkdir "$tmp/bin"
ln -s "$target/debug/anb" "$tmp/bin/anb"
"$tmp/bin/anb" skill "$tmp/skill" >/dev/null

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
mkdir -p "$tmp/pages/documentation"
page "$tmp/skill/references/commands.md" "Commands" "Every anb command with its options and one reply, rendered from the binary." > "$tmp/pages/documentation/commands.md"
page "$tmp/skill/references/messages.md" "Messages" "Every diagnostic and refusal anb prints, with an example and the help line that resolves it, rendered from the binary." > "$tmp/pages/documentation/messages.md"
rendered="documentation/commands.md documentation/messages.md"

# A page shows the binary's output through three comments, which the site
# does not draw:
#
#   <!-- fixture: webhook-delivery -->
#                            the page runs in a git repository made from
#                            scripts/docs-fixtures/webhook-delivery/,
#                            committed by Alice Baker; a later fixture
#                            comment starts the rest of the page again in a
#                            fresh copy, with a fresh home directory
#   <!-- run: <command> -->  runs a command there and shows nothing, for a
#                            step the page tells in words
#   <!-- output -->          the next fenced block is a transcript: each line
#                            that begins with "$ " is run there, in page
#                            order, and is followed by what it printed to
#                            standard output and standard error
#
# Each command runs in a shell of its own at the root of the repository, so a
# cd, a variable or an export ends with its line. The repository has a parent
# directory of its own, where a command may make another checkout, such as
# `git worktree add ../other`.
#
# Two files beside a fixture's directory are optional:
#
#   scripts/docs-fixtures/webhook-delivery.message
#                            the message of the repository's one commit;
#                            "Start the shop" without it
#   scripts/docs-fixtures/webhook-delivery.steps/
#                            files a step uses that are not part of the
#                            repository, such as a patch: a run comment
#                            names a copy of this directory as $STEPS, for
#                            example git apply "$STEPS/retry-after.patch"
#
# The repository's commits carry a fixed date, so a commit hash a page shows
# changes only with the files committed: the version setup writes, the
# skill it installs. The binary runs with an empty home directory, so no
# personal notebook of the machine reaches a page. It dates a record or a
# log entry by the clock, so the date of the run is printed as the
# fixture's day, and a git filter commits a record with the fixture's day
# in place of the date of the run; without it, a hash a page shows would
# change every day. The commands run under the locale C.UTF-8, which keeps
# the arrows and box characters a page prints and sorts by code point, as
# GitHub's runners do: `ls` lists SKILL.md before references there, and in
# the order of the machine's own language elsewhere.
day=2026-12-01
transcript() {
  run="$tmp/runs/$1"
  mkdir -p "$run"
  awk -v run="$run" '
    /^<!-- fixture: .* -->$/ && fixtures++ { part++ }
    { print > (run "/" part + 0 ".md") }
  ' "docs/$1"
  part=0
  while [ -f "$run/$part.md" ]; do
    play "$run/$part.md" "$run/$part/$(basename "$1")" "$run/$part.home" "$run/$part.steps"
    part=$((part + 1))
  done
}
# play <part of a page> <repository> <home> <steps>
play() {
  fixture=$(sed -n 's/^<!-- fixture: \(.*\) -->$/\1/p' "$1" | head -n 1)
  mkdir -p "$2" "$3" "$4"
  cp -R "scripts/docs-fixtures/$fixture/." "$2"
  if [ -d "scripts/docs-fixtures/$fixture.steps" ]; then
    cp -R "scripts/docs-fixtures/$fixture.steps/." "$4"
  fi
  message="$root/scripts/docs-fixtures/$fixture.message"
  if [ ! -f "$message" ]; then
    message="$tmp/start-the-shop"
    echo "Start the shop" > "$message"
  fi
  (
    cd "$2"
    export PATH="$tmp/bin:$PATH" HOME="$3" STEPS="$4" TZ=UTC LC_ALL=C.UTF-8 NO_COLOR=1 GIT_CONFIG_NOSYSTEM=1
    export GIT_AUTHOR_DATE="${day}T09:00:00Z" GIT_COMMITTER_DATE="${day}T09:00:00Z"
    unset ANB_NOTEBOOK ANB_AUTHOR ANB_AGENT ANB_SESSION CODEX_THREAD_ID CLAUDE_ENV_FILE CLICOLOR_FORCE
    git init --quiet --initial-branch=main
    git config user.name "Alice Baker"
    git config user.email alice@example.com
    git config filter.day.clean "sed s/$(date +%Y-%m-%d)/$day/g"
    echo '/.agent-notebook/** filter=day' > .git/info/attributes
    git add --all
    git commit --quiet --file "$message"
    # A command is wrapped as "( command )" with the spaces: a command that
    # begins with "(" would otherwise make "((", which bash reads as
    # arithmetic.
    awk -v day="$day" '
      BEGIN { "date +%Y-%m-%d" | getline today; close("date +%Y-%m-%d") }
      /^<!-- run: .* -->$/ {
        print
        command = substr($0, 11, length($0) - 14)
        if (system("( " command " ) >/dev/null 2>&1") != 0) {
          print "the step `" command "` failed" > "/dev/stderr"
          exit 1
        }
        next
      }
      /^<!-- output -->$/ { print; marked = 1; next }
      marked && /^```/ { print; marked = 0; inside = 1; next }
      inside && /^```/ { print; inside = 0; next }
      inside && /^\$ / {
        print
        command = "( " substr($0, 3) " ) 2>&1"
        while ((command | getline line) > 0) {
          gsub(today, day, line)
          print line
        }
        close(command)
        next
      }
      inside { next }
      { print }
    ' "$1"
  )
}
for path in $(grep -rl '^<!-- fixture: ' docs | sed 's|^docs/||'); do
  mkdir -p "$tmp/pages/$(dirname "$path")"
  transcript "$path" > "$tmp/pages/$path"
  rendered="$rendered $path"
done

if [ "${1:-}" = "--check" ]; then
  status=0
  for path in $rendered; do
    if ! diff -u "docs/$path" "$tmp/pages/$path" >/dev/null 2>&1; then
      echo "docs/$path differs from the binary's rendering; run ./scripts/docs-reference.sh"
      status=1
    fi
  done
  exit $status
fi
for path in $rendered; do
  cp "$tmp/pages/$path" "docs/$path"
  echo "ok: docs/$path rendered"
done
