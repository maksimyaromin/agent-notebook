#!/bin/sh
# Run a built Linux binary in a Debian 12 container and in an Alpine container, and
# exit 1 unless it prints the version Cargo.toml holds in both:
#   scripts/release/check-linux-binary.sh <platform> <path-to-binary>
# <platform> is linux-x64 or linux-arm64 and picks the architecture of the images.
# Debian 12 ships glibc 2.36 and no musl; Alpine ships musl and no glibc. A binary that
# needs either dynamic loader, or a glibc newer than 2.36, does not start in one of them.
set -eu
platform=$1
binary=$2
case "$platform" in
  linux-x64) arch=amd64 ;;
  linux-arm64) arch=arm64 ;;
  *) echo "no Linux platform $platform; use linux-x64 or linux-arm64"; exit 1 ;;
esac
[ -f "$binary" ] || { echo "no binary at $binary"; exit 1; }
binary="$(cd "$(dirname "$binary")" && pwd)/$(basename "$binary")"
cd "$(dirname "$0")/../.."
expected="anb $(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
status=0
for image in \
  debian:12@sha256:1d04200c2ece1d4d75a2a6f8e11ebce7d86a2ae28b34bb2c9cbb3ee9f4953e75 \
  alpine:3.24@sha256:f59abe656b692d901e184be3445e084786602108599d2a51d229c0f5a48c71bf; do
  docker pull --quiet --platform "linux/$arch" "$image" >/dev/null
  printed=$(docker run --rm --platform "linux/$arch" -v "$binary:/usr/local/bin/anb:ro" "$image" anb --version 2>&1) || true
  if [ "$printed" = "$expected" ]; then
    echo "ok: $image printed $printed"
  else
    echo "$image did not print $expected; it printed: $printed"
    status=1
  fi
done
exit $status
