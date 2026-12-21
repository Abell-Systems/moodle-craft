#!/usr/bin/env bash
# Builds the course (with its question bank and quizzes) in the local Moodle and exports build/course.mbz.
# Usage: MOODLE_DIR=/path/to/instance moodle/build.sh path/to/course.toml
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
MOODLE_DIR="${MOODLE_DIR:-$HOME/moodle-local}"
mkdir -p "$HERE/build"
PYTHONPATH="$HERE/.." python3 -m moodle_craft moodle-spec "$1" --out "$HERE/build/course.json"
PYTHONPATH="$HERE/.." python3 -m moodle_craft bank "$1" --out "$HERE/build/bank.xml"
cd "$MOODLE_DIR"
WEB="$(docker compose ps -q web)"
docker cp "$HERE/build/course.json" "$WEB:/tmp/course.json"
docker cp "$HERE/build/bank.xml" "$WEB:/tmp/bank.xml"
docker cp "$HERE/build_course.php" "$WEB:/tmp/build_course.php"
docker compose exec -T -u www-data web php /tmp/build_course.php /tmp/course.json /tmp/bank.xml
docker compose exec -T -u www-data web sh -c 'rm -f /tmp/*.mbz; php admin/cli/backup.php --courseid=$(cat /tmp/courseid) --destination=/tmp >/dev/null && ls /tmp/*.mbz'
docker cp "$WEB:$(docker compose exec -T web sh -c 'ls /tmp/*.mbz' | tr -d '\r')" "$HERE/build/course.mbz"
echo "Backup ready: $HERE/build/course.mbz"
