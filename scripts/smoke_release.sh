#!/bin/sh
# Check that the release binary starts without a window: `moodle-craft --version` prints and exits 0.
set -e
bin="${1:-target/release/moodle-craft}"
out=$("$bin" --version)
case "$out" in moodle-craft\ *) echo "$out" ;; *) echo "unexpected output: $out" >&2; exit 1 ;; esac
