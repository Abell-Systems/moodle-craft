# Graded quizzes: implementation plan

> Piece 4 of `docs/superpowers/specs/2026-12-23-materials-and-exams-design.md`. Executed inline. Decision (teacher-side owner, 2026-12-23): quiz points come out of the hand-graded part of each module; 2 attempts, highest grade, no time limit.

**Goal:** a module's quiz can count for points that Moodle grades by itself, and the audit says how much of it is graded automatically.

**Architecture:** `Module.quiz_points` (optional, 0 = today's practice quiz). The rubric then covers `points - exercise_points - quiz_points`. The plan carries `QuizPlan.max`; the gradebook gets a quiz grade item written in the quiz's own `grades.xml` (as assignments do); `quiz.xml` gets `grade`, 2 attempts, highest grade. Automatic share = questions whose body is not `Essay` over all questions of the module; below 90 % the audit warns and lists the essay questions.

## Task 1: `quiz_points` in the model
- `domain::Module.quiz_points: f64`; `course_toml` reads optional `quiz_points`; MCP `propose_course_draft` schema and `get_course` expose it.
- `validate`: rubric expected total = `points - exercise_points - quiz_points`; new error `P003` when `quiz_points > 0` and the module has no questions («El módulo «X» reserva N puntos para el cuestionario, pero no tiene preguntas.»).
- Tests: `should_expect_the_rubric_to_leave_out_quiz_points`, `should_report_quiz_points_without_questions`, `should_read_quiz_points_from_course_toml`.

## Task 2: plan and gradebook
- `QuizPlan.max: f64`; `graded_items` fallback deliverable uses `points - exercise - quiz`.
- `gradebook`: `SectionGrades.quiz: Option<Item>`; category max includes the quiz.
- Tests: `should_plan_the_quiz_with_its_points`, `should_not_grade_a_quiz_without_quiz_points`.

## Task 3: the quiz in the `.mbz`
- `write_quiz` takes `max` and the grade `Item`+category; `quiz.xml` `<grade>`, `<attempts_number>2`, `grademethod 1`; `grades.xml` + `inforef` grade item (`mod`/`quiz`).
- Tests in `mbz_quiz.rs`: `should_write_a_graded_quiz_with_two_attempts_when_it_has_points`, `should_keep_the_practice_quiz_when_it_has_no_points`.
- Oracle: restore in the local Moodle; quiz row has `grade`, `attempts`; grade item of the quiz exists under the module category; delete the course after.

## Task 4: automatic share
- `application::automatic_share(questions) -> (auto, total)`; `validate_quizzes(course)` warns `Q101` below 90 % for modules with `quiz_points`; the audit report shows «Corrección automática» per module.
- Tests: `should_count_essay_questions_as_manual`, `should_warn_when_a_graded_quiz_is_mostly_manual`, `should_show_the_automatic_share_in_the_report`.

## Task 5: skill and docs
- Skill/format guide: set `quiz_points` only after asking her; prefer self-graded types; never leave the rubric total unchanged when `quiz_points` is set. `docs/AI.md`, `docs/UX-REVIEW.md`.

**Cut from the design:** the per-question `manual_grading_reason`. An essay in a graded quiz is manual by definition and the warning lists every one of them. Add the reason only if the teacher wants to justify each.
