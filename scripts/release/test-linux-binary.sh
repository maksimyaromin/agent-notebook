#!/bin/sh
set -eu
fixture=$(mktemp -d)
trap 'rm -rf "$fixture"' 0
mkdir -p "$fixture/scripts/release" "$fixture/bin"
cp "$(dirname "$0")/check-linux-binary.sh" "$fixture/scripts/release/check-linux-binary.sh"
checker="$fixture/scripts/release/check-linux-binary.sh"
printf '[workspace.package]\nversion = "0.9.0"\n' > "$fixture/Cargo.toml"
: > "$fixture/anb"

# Docker stands in for the containers: `run` prints what the binary would print in
# the image it names, Debian or Alpine.
cat > "$fixture/bin/docker" <<'EOF'
#!/bin/sh
[ "$1" = run ] || exit 0
case "$*" in
  *debian:*) printf '%s\n' "$DEBIAN_PRINTS" ;;
  *alpine:*) printf '%s\n' "$ALPINE_PRINTS" ;;
esac
EOF
chmod +x "$fixture/bin/docker"
PATH="$fixture/bin:$PATH"
export PATH DEBIAN_PRINTS ALPINE_PRINTS

accept() {
  if ! sh "$checker" "$1" "$2" >/dev/null 2>&1; then
    echo "expected the binary to pass on $1 with Debian printing '$DEBIAN_PRINTS' and Alpine '$ALPINE_PRINTS'" >&2
    exit 1
  fi
}

refuse() {
  if sh "$checker" "$1" "$2" >/dev/null 2>&1; then
    echo "expected the binary to fail on $1 with Debian printing '$DEBIAN_PRINTS' and Alpine '$ALPINE_PRINTS'" >&2
    exit 1
  fi
}

DEBIAN_PRINTS='anb 0.9.0' ALPINE_PRINTS='anb 0.9.0'
accept linux-x64 "$fixture/anb"
accept linux-arm64 "$fixture/anb"
refuse linux-x86 "$fixture/anb"
refuse linux-x64 "$fixture/missing"

DEBIAN_PRINTS="anb: /lib/aarch64-linux-gnu/libc.so.6: version \`GLIBC_2.39' not found (required by anb)"
refuse linux-arm64 "$fixture/anb"

DEBIAN_PRINTS='anb 0.9.0' ALPINE_PRINTS='exec /usr/local/bin/anb: no such file or directory'
refuse linux-arm64 "$fixture/anb"

DEBIAN_PRINTS='anb 0.8.0' ALPINE_PRINTS='anb 0.8.0'
refuse linux-x64 "$fixture/anb"
echo 'ok: a Linux binary passes only when it prints the package version on Debian 12 and on Alpine'
