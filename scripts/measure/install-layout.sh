#!/usr/bin/env bash
# Records where one way of installing the npm package @supolka/agent-notebook
# puts its files: the anb the shell finds, the launcher it runs, the native
# binary the launcher starts, and the files around that binary that could
# tell the way apart. It installs one version, records, updates to a newer
# one when given and records again, all inside the directory it is given.
#
# Usage: scripts/measure/install-layout.sh <way> <directory> <version> [<newer version>]
#
# Ways: npm, pnpm, yarn, bun, volta, deno, mise and vite-plus install a global
# command; npx, pnpm-dlx, bunx and yarn-dlx run from a cache; npm-project,
# pnpm-project, yarn-project and bun-project add a dependency to a project.
# The manager must be on PATH: the script measures the version it finds.
#
# The directory must be new or empty. Every command runs from / with an
# empty environment, with HOME and TMPDIR inside <directory>, so that no
# manager writes into the home directory of the person who runs it. Each
# manager keeps its default layout under that home; where a default lies
# outside the home (npm's prefix, Yarn's prefix), the script sets it inside
# <directory>.
# PATH holds links to node, npm, npx and the manager's own programs, taken
# from the PATH the script was started with, and the system directories, so
# that an anb installed elsewhere is never the one measured. The script
# downloads the package from the registry, so the gate does not run it.
set -euo pipefail

usage="usage: $0 npm|pnpm|yarn|bun|volta|deno|mise|vite-plus|npx|pnpm-dlx|bunx|yarn-dlx|npm-project|pnpm-project|yarn-project|bun-project <directory> <version> [<newer version>]"
way="${1:-}" directory="${2:-}" version="${3:-}" newer="${4:-}"
case "$way" in
  npm | pnpm | yarn | bun | volta | deno | mise | vite-plus) ;;
  npx | pnpm-dlx | bunx | yarn-dlx) ;;
  npm-project | pnpm-project | yarn-project | bun-project) ;;
  *)
    echo "$usage" >&2
    exit 2
    ;;
esac
if [ -z "$directory" ] || [ -z "$version" ]; then
  echo "$usage" >&2
  exit 2
fi

if [ -z "${INSTALL_LAYOUT_CLEAN:-}" ]; then
  if [ -e "$directory" ] && [ -n "$(ls -A "$directory")" ]; then
    echo "$directory is not empty: give a new directory for each run" >&2
    exit 2
  fi
  mkdir -p "$directory"
  exec env -i INSTALL_LAYOUT_CLEAN=1 PATH="$PATH" bash "$0" "$@"
fi

package="@supolka/agent-notebook"
directory="$(cd "$directory" && pwd -P)"
inherited="$PATH"
mkdir -p "$directory/bin"
export PATH="$directory/bin:/usr/bin:/bin:/usr/sbin:/sbin"
export HOME="$directory/home" TMPDIR="$directory/tmp" LANG=C.UTF-8
mkdir -p "$HOME" "$TMPDIR"
log="$directory/commands.log"
project="$directory/project"
program_directories=()
# pnpm and Yarn read the package.json and the workspace above the working
# directory, and obey a packageManager field there by running another
# version of themselves or by refusing to run. From / they find none; a
# project's commands run in the project.
cd /

# The paths printed name the directory as <directory>, its home as ~, and
# a directory that holds a program link_programs took from the PATH the
# script was started with as <PATH>, so that a record names no directory
# of the machine it ran on.
mask_paths() {
  local expressions=(-e "s#$HOME#~#g" -e "s#$directory#<directory>#g") program_directory
  for program_directory in "${program_directories[@]}"; do
    expressions+=(-e "s#$program_directory/#<PATH>/#g")
  done
  sed "${expressions[@]}"
}

# Puts each program named in the arguments, as the PATH the script was
# started with finds it, into <directory>/bin: a link to an executable, and
# a script that runs a script, since Yarn 1 finds its own files beside the
# path it was started from. A link keeps the name a program was started by,
# which mise's shims and bunx depend on.
link_programs() {
  local program found
  for program in "$@"; do
    found="$(PATH="$inherited" command -v "$program")" || {
      echo "$program is not on PATH" >&2
      exit 2
    }
    program_directories+=("$(dirname "$found")" "$(dirname "$(realpath "$found")")")
    if [ "$(head -c 2 "$found")" = '#!' ]; then
      printf '#!/bin/sh\nexec "%s" "$@"\n' "$found" > "$directory/bin/$program"
      chmod +x "$directory/bin/$program"
    else
      ln -s "$found" "$directory/bin/$program"
    fi
  done
}

# Runs the command in its arguments with its output in the log, and prints it.
run() {
  local status=0
  printf -- "- command: \`%s\`\n" "$*" | mask_paths
  printf '$ %s\n' "$*" >> "$log"
  "$@" >> "$log" 2>&1 || status=$?
  if [ "$status" -ne 0 ]; then
    printf -- '- the command exited with code %s; its output is in %s\n' "$status" "$log" | mask_paths
  fi
  return "$status"
}

# Yarn 1 obeys the packageManager field of the nearest package.json above
# the working directory that has one, and refuses to run when it names
# another manager. Yarn 4 takes a package.json above as the project's root
# unless the project holds a yarn.lock. A Yarn project of its own has both.
make_project() {
  local manager_field=""
  mkdir -p "$project"
  if [ "$manager" = yarn ]; then
    manager_field="$(printf ',\n  "packageManager": "yarn@%s"' "$(yarn --version)")"
    : > "$project/yarn.lock"
  fi
  printf '{\n  "name": "shop",\n  "version": "1.0.0",\n  "private": true%s\n}\n' "$manager_field" > "$project/package.json"
}

# Prepares the way and sets "manager", the program the way runs.
prepare() {
  if PATH="$inherited" command -v node > /dev/null; then
    link_programs node
  fi
  case "$way" in
    npm | npx | npm-project)
      manager=npm
      # npm's default global prefix is the Node installation itself.
      export npm_config_prefix="$directory/npm-prefix"
      export PATH="$npm_config_prefix/bin:$PATH"
      ;;
    pnpm | pnpm-dlx | pnpm-project)
      manager=pnpm
      # The directory pnpm setup chooses on each system; pnpm add --global
      # refuses to run while PNPM_HOME is unset.
      if [ "$(uname -s)" = Darwin ]; then
        export PNPM_HOME="$HOME/Library/pnpm"
      else
        export PNPM_HOME="$HOME/.local/share/pnpm"
      fi
      export PATH="$PNPM_HOME/bin:$PNPM_HOME:$PATH"
      ;;
    yarn | yarn-dlx | yarn-project)
      manager=yarn
      # Yarn 1 links global commands into the bin of Node's prefix unless
      # its own prefix is set.
      printf 'prefix "%s"\n' "$HOME/.yarn" > "$HOME/.yarnrc"
      export PATH="$HOME/.yarn/bin:$PATH"
      ;;
    bun | bunx | bun-project)
      manager=bun
      export PATH="$HOME/.bun/bin:$PATH"
      ;;
    volta)
      manager=volta
      export VOLTA_HOME="$HOME/.volta"
      export PATH="$VOLTA_HOME/bin:$PATH"
      ;;
    deno)
      manager=deno
      export PATH="$HOME/.deno/bin:$PATH"
      ;;
    mise)
      manager=mise
      export MISE_YES=1
      export PATH="$HOME/.local/share/mise/shims:$PATH"
      ;;
    vite-plus)
      manager=vp
      export PATH="$HOME/.local/share/vite-plus/bin:$PATH"
      ;;
  esac
  case "$manager" in
    npm) link_programs npm npx ;;
    bun) link_programs bun bunx ;;
    volta) link_programs volta volta-shim volta-migrate ;;
    *) link_programs "$manager" ;;
  esac
  case "$way" in
    *-project) make_project ;;
  esac
}

# Installs the package at the version $1, or updates it to that version
# when $2 is "update".
install() {
  local spec="$package@$1"
  case "$way" in
    npm) run npm install --global "$spec" ;;
    pnpm) run pnpm add --global "$spec" ;;
    yarn) run yarn global add "$spec" ;;
    bun) run bun add --global "$spec" ;;
    volta) run volta install "$spec" ;;
    deno)
      if [ "$2" = update ]; then
        run deno install --global --allow-all --force --name anb "npm:$spec"
      else
        run deno install --global --allow-all --name anb "npm:$spec"
      fi
      ;;
    # aube, the package manager mise installs npm packages with, refuses a
    # package with few weekly downloads when no terminal is attached, unless
    # the tool's allow_low_downloads option is set.
    mise) run mise use --global "npm:${package}[allow_low_downloads=true]@$1" ;;
    vite-plus) run vp install --global "$spec" ;;
    npm-project) (cd "$project" && run npm install --save-dev "$spec") ;;
    pnpm-project) (cd "$project" && run pnpm add --save-dev "$spec") ;;
    yarn-project) (cd "$project" && run yarn add --dev "$spec") ;;
    bun-project) (cd "$project" && run bun add --dev "$spec") ;;
  esac
}

# Sets "anb" to the command that runs the installed anb at the version $1.
choose_command() {
  case "$way" in
    npx) anb=(npx --yes "$package@$1") ;;
    pnpm-dlx) anb=(pnpm dlx "$package@$1") ;;
    bunx) anb=(bunx --package "$package@$1" anb) ;;
    yarn-dlx) anb=(yarn dlx --package "$package@$1" anb) ;;
    yarn-project) anb=(yarn --cwd "$project" run anb) ;;
    *-project) anb=("$project/node_modules/.bin/anb") ;;
    *) anb=(anb) ;;
  esac
}

# The executable of the process $1, with its links resolved.
read_executable() {
  if [ -e "/proc/$1/exe" ]; then
    readlink -f "/proc/$1/exe"
  else
    lsof -a -p "$1" -d txt -Fn 2> /dev/null | sed -n 's/^n//p' | head -1
  fi
}

# Whether the process $1 runs: neither gone nor a zombie waiting for its
# parent, which still answers kill -0.
is_alive() {
  local state
  if [ -e "/proc/$1/stat" ]; then
    state="$(sed 's/^.*) \([A-Za-z]\).*/\1/' "/proc/$1/stat")"
  else
    state="$(ps -o stat= -p "$1")" || return 1
  fi
  [ "${state#Z}" = "$state" ]
}

# The command line of the process $1.
read_arguments() {
  if [ -e "/proc/$1/cmdline" ]; then
    tr '\0' ' ' < "/proc/$1/cmdline" | sed 's/ $//'
  else
    ps -o args= -p "$1"
  fi
}

read_parent() {
  if [ -e "/proc/$1/stat" ]; then
    sed 's/^.*) [A-Za-z] \([0-9]*\).*/\1/' "/proc/$1/stat"
  else
    ps -o ppid= -p "$1" | tr -d ' '
  fi
}

# The processes that may be anb: every process on Linux, where reading its
# executable is cheap, and on macOS those whose command name ends in anb,
# since lsof takes a moment for each process.
list_candidates() {
  if [ -d /proc/self ]; then
    for entry in /proc/[0-9]*; do
      echo "${entry#/proc/}"
    done
  else
    ps -axo pid=,comm= | awk '$2 ~ /anb(\.exe)?$/ { print $1 }'
  fi
}

# Runs anb on a notebook whose configuration files are named pipes, so that
# anb waits when it opens one: `config`, which an anb of format 1 reads, or
# `config.toml`, which one of format 2 reads. While it waits, finds among the
# descendants of the command the process whose executable is named anb, sets
# "binary" to that executable, and prints the executables from the command
# down to it and the files around the binary, which a run-once cache may
# delete as soon as the command ends.
observe_binary() {
  local notebook="$directory/notebook" started pid ancestor chain="" found="" launched_by="" deadline=$((SECONDS + 60))
  binary=""
  rm -rf "$notebook"
  mkdir -p "$notebook/.agent-notebook"
  mkfifo "$notebook/.agent-notebook/config" "$notebook/.agent-notebook/config.toml"
  "${anb[@]}" --notebook "$notebook/.agent-notebook" list >> "$log" 2>&1 &
  started=$!
  while [ -z "$found" ] && [ "$SECONDS" -lt "$deadline" ] && is_alive "$started"; do
    for pid in $(list_candidates); do
      case "$(read_executable "$pid" 2> /dev/null || true)" in
        */anb | */anb.exe) ;;
        *) continue ;;
      esac
      ancestor="$pid"
      while [ -n "$ancestor" ] && [ "$ancestor" -gt 1 ] && [ "$ancestor" != "$started" ]; do
        ancestor="$(read_parent "$ancestor" 2> /dev/null || true)"
      done
      if [ "$ancestor" = "$started" ]; then
        found="$pid"
        break
      fi
    done
    [ -n "$found" ] || sleep 0.1
  done
  if [ -n "$found" ]; then
    binary="$(read_executable "$found")"
    launched_by="$(read_arguments "$(read_parent "$found")")"
    pid="$found"
    while [ "$pid" != "$started" ]; do
      chain=" -> $(basename "$(read_executable "$pid")")$chain"
      pid="$(read_parent "$pid")"
    done
    chain="$(basename "$(read_executable "$started")")$chain"
  fi
  if [ -n "$binary" ]; then
    printf -- '- processes: %s\n' "$chain"
    printf -- '- the process that starts anb: %s\n' "$launched_by" | mask_paths
    printf -- '- binary: %s\n' "$binary" | mask_paths
    observe_marks
  else
    echo "- binary: no process named anb was seen"
  fi
  # A writer that opens a pipe and closes it releases an anb that waits on
  # the pipe, or one that opens it later, and anb reads it as empty. A
  # writer whose pipe no anb opened still waits once anb has exited.
  local pipe writers=()
  for pipe in "$notebook/.agent-notebook/config" "$notebook/.agent-notebook/config.toml"; do
    : > "$pipe" &
    writers+=("$!")
  done
  wait "$started" || true
  kill "${writers[@]}" 2> /dev/null || true
  wait "${writers[@]}" 2> /dev/null || true
}

# What the shell finds for anb, and what that file is.
observe_command() {
  local found
  case "${anb[0]}" in
    anb) found="$(command -v anb || true)" ;;
    /*) found="${anb[0]}" ;;
    *)
      printf -- "- anb is run as: \`%s\`\n" "${anb[*]}" | mask_paths
      return
      ;;
  esac
  if [ ! -e "$found" ]; then
    echo "- the shell finds no anb"
    return
  fi
  if [ -L "$found" ]; then
    printf -- '- anb on PATH: %s, a link to %s\n' "$found" "$(readlink "$found")" | mask_paths
  elif [ "$(head -c 2 "$found")" = '#!' ]; then
    printf -- '- anb on PATH: %s, a script that starts with: %s\n' "$found" "$(head -1 "$found")" | mask_paths
  else
    printf -- '- anb on PATH: %s, a file\n' "$found" | mask_paths
  fi
  printf -- '- launcher: %s\n' "$(realpath "$found")" | mask_paths
}

# The files in each directory from the binary's directory up to the home
# or <directory>, whichever it reaches first: every entry that is not a
# directory, and every entry whose name begins with a dot. A package.json
# is shown with its name and version, and whether it names the package as
# a dependency.
observe_marks() {
  local at entry name
  [ -n "$binary" ] || return 0
  case "$binary" in
    "$directory"/*) ;;
    *)
      echo "- the binary is outside <directory>, so this run measured another anb"
      return 0
      ;;
  esac
  echo "- around the binary, from its directory upwards:"
  at="$(dirname "$binary")"
  while [ "$at" != "$directory" ] && [ "$at" != "$HOME" ] && [ "$at" != / ]; do
    local marks=()
    for entry in "$at"/* "$at"/.[!.]*; do
      [ -e "$entry" ] || [ -L "$entry" ] || continue
      name="$(basename "$entry")"
      if [ "$name" = package.json ]; then
        name="package.json (name $(read_field name "$entry"), version $(read_field version "$entry")"
        if grep -q "\"$package\": *\"" "$entry"; then
          name="$name, names $package"
        fi
        name="$name)"
      elif [ -d "$entry" ] && [ "${name#.}" = "$name" ]; then
        continue
      fi
      marks+=("$name")
    done
    if [ "${#marks[@]}" -gt 0 ]; then
      printf '  - %s/: %s\n' "$at" "$(printf '%s, ' "${marks[@]}" | sed 's/, $//')" | mask_paths
    fi
    at="$(dirname "$at")"
  done
}

# The value of the first field $1 in the JSON file $2, as written there.
read_field() {
  local value
  value="$(grep -m1 -o "\"$1\": *\"[^\"]*\"" "$2" | sed 's/.*: *//' || true)"
  printf '%s' "${value:-none}"
}

# The line of $1 that anb --version printed, which a manager that runs anb
# may follow with lines of its own; the last line when anb printed none.
find_version_line() {
  local line
  line="$(printf '%s\n' "$1" | grep -m1 '^anb ' || true)"
  printf '%s' "${line:-$(printf '%s' "$1" | tail -1)}"
}

observe_version() {
  local output status=0
  output="$("${anb[@]}" --version 2>&1)" || status=$?
  printf -- '- anb --version: %s (exit %s)\n' "$(find_version_line "$output")" "$status" | mask_paths
}

observe() {
  choose_command "$1"
  observe_command
  observe_version
  observe_binary
}

# The run-once ways install nothing ahead: their first run fetches the
# package.
fetch_or_install() {
  case "$way" in
    npx | pnpm-dlx | bunx | yarn-dlx)
      choose_command "$1"
      run "${anb[@]}" --version || true
      ;;
    *) install "$1" "$2" || true ;;
  esac
}

prepare
# Vite+ sets itself up the first time it runs and prints that instead of
# its version.
"$manager" --version >> "$log" 2>&1 || true
manager_version="$("$manager" --version 2>&1 | head -1)"
printf '# %s on %s %s, %s %s, %s\n\n' "$way" "$(uname -s)" "$(uname -m)" "$manager" \
  "${manager_version#"$manager "}" "$(date +%F)"
if command -v node > /dev/null; then
  printf 'node %s\n\n' "$(node --version)"
fi
# Volta runs a package's commands with a Node it installed itself.
if [ "$way" = volta ]; then
  run volta install "node@$(node --version | sed 's/^v//')"
  echo
fi

printf '## %s\n\n' "$version"
fetch_or_install "$version" install
observe "$version"
binary_before="$binary"
found_before="$(command -v anb || true)"

if [ -n "$newer" ]; then
  printf '\n## %s, after the update\n\n' "$newer"
  fetch_or_install "$newer" update
  observe "$newer"
  if [ -n "$found_before" ] && [ "$found_before" = "$(command -v anb || true)" ]; then
    echo "- the shell finds anb at the same path as before the update"
  fi
  if [ -n "$binary_before" ] && [ "$binary_before" = "$binary" ]; then
    echo "- the binary is at the same path as before the update"
  elif [ -n "$binary_before" ] && [ -n "$binary" ]; then
    echo "- the binary is at another path than before the update"
  fi
fi
