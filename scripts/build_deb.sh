#!/bin/sh
# Builds moodle-craft-linux-x86_64.deb from target/release/moodle-craft and packaging/.
# Usage: scripts/build_deb.sh VERSION [OUT.deb]
set -e
version="${1:?version}"
out="${2:-moodle-craft-linux-x86_64.deb}"
root="$(cd "$(dirname "$0")/.." && pwd)"
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
install -Dm755 "$root/target/release/moodle-craft" "$stage/usr/bin/moodle-craft"
install -Dm755 "$root/target/release/moodle-craft-mcp" "$stage/usr/bin/moodle-craft-mcp"
install -Dm644 "$root/packaging/moodle-craft.desktop" "$stage/usr/share/applications/moodle-craft.desktop"
install -Dm644 "$root/packaging/moodle-craft.png" "$stage/usr/share/icons/hicolor/512x512/apps/moodle-craft.png"
mkdir -p "$stage/DEBIAN"
cat > "$stage/DEBIAN/control" <<EOF
Package: moodle-craft
Version: $version
Section: education
Priority: optional
Architecture: amd64
Maintainer: Abell Systems <noreply@github.com>
Depends: libc6 (>= 2.39), libgl1, libxkbcommon0
Recommends: xdg-desktop-portal
Description: Moodle course builder with a traceable question bank
 Reads a course, checks that every question is backed by its source
 documents, and writes a Moodle 5.1 backup (.mbz) ready to restore.
EOF
dpkg-deb --build --root-owner-group "$stage" "$out" > /dev/null
echo "$out"
