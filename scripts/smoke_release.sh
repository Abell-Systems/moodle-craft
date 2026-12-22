#!/bin/sh
# Check the release binaries start without a window:
#   `moodle-craft --version` prints and exits 0;
#   `moodle-craft-mcp` answers initialize, tools/list and get_course for a folder with spaces and accents.
set -e
bin="${1:-target/release/moodle-craft}"
mcp="${2:-target/release/moodle-craft-mcp}"
out=$("$bin" --version)
case "$out" in moodle-craft\ *) echo "$out" ;; *) echo "unexpected output: $out" >&2; exit 1 ;; esac
dir="$(mktemp -d)/curso ñandú"
mkdir -p "$dir"
answers=$(printf '%s\n%s\n%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
  '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_course","arguments":{}}}' | "$mcp" "$dir")
for expected in '"protocolVersion"' '"propose_question"' '"propose_course_draft"' 'exists'; do
  case "$answers" in *"$expected"*) ;; *) echo "moodle-craft-mcp did not answer with $expected: $answers" >&2; exit 1 ;; esac
done
echo "moodle-craft-mcp answers"
