#!/usr/bin/env bash
# Restores a .mbz in the local Moodle (docker, ~/moodle-local) and dumps normalised rows of a course,
# so two courses (for example the Python-built one and the Rust-built one) can be compared.
#   moodle_oracle.sh restore FILE.mbz      prints the new course id
#   moodle_oracle.sh dump COURSEID         prints normalised rows (no ids, no timestamps, no course names)
#   moodle_oracle.sh compare A B           exit 0 when dump A == dump B, else prints the diff and exits 1
#   moodle_oracle.sh delete COURSEID       deletes a course (clean up after a check)
# Credentials are read from $MOODLE_DIR/.env and never printed.
set -euo pipefail
MOODLE_DIR="${MOODLE_DIR:-$HOME/moodle-local}"

compose() { (cd "$MOODLE_DIR" && docker compose "$@"); }

sql() {  # reads SQL on stdin
  # shellcheck disable=SC1091
  set -a; . "$MOODLE_DIR/.env"; set +a
  compose exec -T -e P="$DBPASS" db sh -c 'mariadb -umoodle -p"$P" moodle --default-character-set=utf8mb4 --batch --skip-column-names'
}

restore() {
  local file="$1" web
  web="$(compose ps -q web)"
  docker cp "$file" "$web:/tmp/oracle.mbz"
  compose exec -T -u www-data web php admin/cli/restore_backup.php --file=/tmp/oracle.mbz --categoryid=1 \
    | sed -n 's/^== ID del curso restaurado: \([0-9]*\) ==$/\1/p'
  compose exec -T web rm -f /tmp/oracle.mbz
}

dump() {
  local c="$1"
  sql <<SQL
SET @c = $c;
SET SESSION group_concat_max_len = 100000;
SELECT '== sections';
SELECT section, name FROM mdl_course_sections WHERE course=@c ORDER BY section;
SELECT '== activities';
SELECT 'page', name FROM mdl_page WHERE course=@c
UNION ALL SELECT 'forum', name FROM mdl_forum WHERE course=@c
UNION ALL SELECT 'assign', CONCAT(name,'|grade=',grade) FROM mdl_assign WHERE course=@c
UNION ALL SELECT 'quiz', name FROM mdl_quiz WHERE course=@c
UNION ALL SELECT 'resource', CONCAT(name,'|',(SELECT GROUP_CONCAT(f.filename) FROM mdl_files f JOIN mdl_context x ON x.id=f.contextid JOIN mdl_course_modules cm ON cm.id=x.instanceid AND cm.instance=mdl_resource.id WHERE f.component='mod_resource' AND f.filename<>'.')) FROM mdl_resource WHERE course=@c
UNION ALL SELECT 'qbank', 'bank' FROM mdl_course_modules cm JOIN mdl_modules m ON m.id=cm.module WHERE cm.course=@c AND m.name='qbank'
ORDER BY 1, 2;
SELECT '== categories';
SELECT c.name, IFNULL(p.name,'') FROM mdl_question_categories c
  LEFT JOIN mdl_question_categories p ON p.id=c.parent
  JOIN mdl_context x ON x.id=c.contextid AND x.contextlevel=70
  JOIN mdl_course_modules cm ON cm.id=x.instanceid AND cm.course=@c
  WHERE c.name <> 'top' ORDER BY c.name;
CREATE TEMPORARY TABLE oq AS
  SELECT q.*, c.name AS catname FROM mdl_question q
  JOIN mdl_question_versions qv ON qv.questionid=q.id
  JOIN mdl_question_bank_entries e ON e.id=qv.questionbankentryid
  JOIN mdl_question_categories c ON c.id=e.questioncategoryid
  JOIN mdl_context x ON x.id=c.contextid AND x.contextlevel=70
  JOIN mdl_course_modules cm ON cm.id=x.instanceid AND cm.course=@c;
SELECT '== questions';
SELECT catname, qtype, name, REPLACE(questiontext,'\n',' '), REPLACE(generalfeedback,'\n',' '), defaultmark, penalty FROM oq ORDER BY catname, name;
SELECT '== answers';
SELECT q.name, REPLACE(a.answer,'\n',' '), a.fraction, REPLACE(a.feedback,'\n',' ') FROM oq q JOIN mdl_question_answers a ON a.question=q.id ORDER BY q.name, a.id;
SELECT '== options';
SELECT 'shortanswer', q.name, o.usecase FROM oq q JOIN mdl_qtype_shortanswer_options o ON o.questionid=q.id
UNION ALL SELECT 'multichoice', q.name, CONCAT_WS('|',o.single,o.shuffleanswers,o.answernumbering,o.shownumcorrect) FROM oq q JOIN mdl_qtype_multichoice_options o ON o.questionid=q.id
UNION ALL SELECT 'essay', q.name, CONCAT_WS('|',o.responseformat,o.responserequired,o.attachments,REPLACE(o.graderinfo,'\n',' ')) FROM oq q JOIN mdl_qtype_essay_options o ON o.questionid=q.id
UNION ALL SELECT 'truefalse', q.name, CONCAT_WS('|',(SELECT fraction FROM mdl_question_answers WHERE id=t.trueanswer),(SELECT fraction FROM mdl_question_answers WHERE id=t.falseanswer)) FROM oq q JOIN mdl_question_truefalse t ON t.question=q.id
UNION ALL SELECT 'numerical', q.name, CONCAT_WS('|',n.tolerance) FROM oq q JOIN mdl_question_numerical n ON n.question=q.id
UNION ALL SELECT 'numerical_options', q.name, CONCAT_WS('|',o.showunits,o.unitsleft,o.unitgradingtype,o.unitpenalty) FROM oq q JOIN mdl_question_numerical_options o ON o.question=q.id
UNION ALL SELECT 'calculated', q.name, CONCAT_WS('|',k.tolerance,k.tolerancetype,k.correctanswerlength,k.correctanswerformat) FROM oq q JOIN mdl_question_calculated k ON k.question=q.id
UNION ALL SELECT 'calculated_options', q.name, CONCAT_WS('|',o.synchronize,o.single,o.shuffleanswers,o.answernumbering) FROM oq q JOIN mdl_question_calculated_options o ON o.question=q.id
ORDER BY 1, 2;
SELECT '== datasets (values excluded: the numbers differ by design)';
SELECT q.name, d.name, d.type, d.options, d.itemcount, (SELECT COUNT(*) FROM mdl_question_dataset_items i WHERE i.definition=d.id)
  FROM oq q JOIN mdl_question_datasets s ON s.question=q.id JOIN mdl_question_dataset_definitions d ON d.id=s.datasetdefinition ORDER BY q.name, d.name;
SELECT '== quizzes';
SELECT name, grade, sumgrades, attempts, preferredbehaviour, questionsperpage, reviewattempt, reviewcorrectness, reviewmarks,
  reviewspecificfeedback, reviewgeneralfeedback, reviewrightanswer, reviewoverallfeedback FROM mdl_quiz WHERE course=@c ORDER BY name;
SELECT '== quiz slots';
SELECT z.name, s.slot, s.maxmark, q.name FROM mdl_quiz z JOIN mdl_quiz_slots s ON s.quizid=z.id
  JOIN mdl_question_references r ON r.itemid=s.id AND r.component='mod_quiz' AND r.questionarea='slot'
  JOIN mdl_question_versions qv ON qv.questionbankentryid=r.questionbankentryid
  JOIN mdl_question q ON q.id=qv.questionid WHERE z.course=@c ORDER BY z.name, s.slot;
SELECT '== grade items';
SELECT IFNULL(i.itemname,''), i.itemtype, IFNULL(i.itemmodule,''), i.grademax, i.grademin, IFNULL(g.fullname,'') FROM mdl_grade_items i
  LEFT JOIN mdl_grade_categories g ON g.id=i.categoryid WHERE i.courseid=@c ORDER BY i.itemtype, i.itemname;
SELECT '== grade categories';
SELECT fullname, aggregation FROM mdl_grade_categories WHERE courseid=@c ORDER BY fullname;
SELECT '== rubrics';
SELECT a2.name, rc.sortorder, rc.description, (SELECT GROUP_CONCAT(CONCAT(rl.score,':',rl.definition) ORDER BY rl.score SEPARATOR ';') FROM mdl_gradingform_rubric_levels rl WHERE rl.criterionid=rc.id)
  FROM mdl_gradingform_rubric_criteria rc JOIN mdl_grading_definitions d ON d.id=rc.definitionid JOIN mdl_grading_areas ga ON ga.id=d.areaid
  JOIN mdl_context x ON x.id=ga.contextid JOIN mdl_course_modules cm ON cm.id=x.instanceid AND cm.course=@c
  JOIN mdl_assign a2 ON a2.id=cm.instance ORDER BY a2.name, rc.sortorder;
SQL
}

delete() {
  local web
  web="$(compose ps -q web)"
  cat > /tmp/oracle_delete.php <<PHP
<?php
define('CLI_SCRIPT', true);
require('/var/www/html/config.php');
require_once(\$CFG->dirroot.'/course/lib.php');
\\core\\session\\manager::set_user(get_admin());
delete_course((int)\$argv[1], false);
PHP
  docker cp /tmp/oracle_delete.php "$web:/tmp/oracle_delete.php"
  compose exec -T -u www-data web php /tmp/oracle_delete.php "$1" > /dev/null
  compose exec -T web rm -f /tmp/oracle_delete.php
  rm -f /tmp/oracle_delete.php
}

compare() {
  local a b
  a="$(mktemp)"; b="$(mktemp)"
  trap 'rm -f "$a" "$b"' RETURN
  dump "$1" > "$a"; dump "$2" > "$b"
  [ -s "$a" ] || { echo "empty dump for course $1" >&2; return 2; }
  diff -u --label "course $1" --label "course $2" "$a" "$b"
}

case "${1:-}" in
  restore) restore "$2" ;;
  dump) dump "$2" ;;
  compare) compare "$2" "$3" ;;
  delete) delete "$2" ;;
  *) echo "usage: $0 restore FILE.mbz | dump COURSEID | compare A B | delete COURSEID" >&2; exit 64 ;;
esac
