# Rust foundation and `.mbz` writer: implementation plan (plan 1 of 4)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A Rust workspace that loads `course.toml` into a domain model and writes a Moodle 5.1 course backup (`.mbz`) that restores in the local Moodle and matches the course the Python and PHP path builds today.

**Architecture:** Cargo workspace, one crate per layer (`domain`, `application`, `infrastructure`; the `desktop` crate comes in plan 4). The `.mbz` writer is template-based: it emits the XML files of the reference backup the Python/PHP path produced, with the course's values in them. A shell oracle restores any `.mbz` into the local Moodle and dumps normalised database rows so the Rust output can be diffed against the reference course.

**Tech Stack:** Rust (stable, edition 2024), `serde` + `toml_edit` (course file), `zip` (package), `quick-xml` (XML writing), Bash + Docker Moodle 5.1 at `localhost:8080` (`~/moodle-local`) as the oracle.

**Spec:** `docs/superpowers/specs/2026-12-22-rust-desktop-design.md`

**The other plans** (written when this one is done): 2 = core port (validation, sources check, audit report, approval, Moodle XML bank); 3 = source readers (PDF, PPTX, DOCX, text); 4 = desktop window (egui) and Windows/Linux packaging.

## Global Constraints
- Target **Moodle 5.1**, backup version `2025100600`; other versions are out of scope.
- Windows and Linux; no network access; no personal data or secrets in the repo; fictional data in tests.
- Code, comments, docs and commits in English; text a teacher reads at run time is Spanish.
- Dependencies point inward: `domain` ← `application` ← `infrastructure`. `domain` has no I/O and no third-party crates except `serde`.
- Tests are named `should_x_when_y`; mocks only at ports (filesystem), never between layers.
- `course.toml` keeps the format of `docs/SPEC-FORMAT.md` exactly; `examples/atlantica-studio/course.toml` is the golden input.
- The Python tool and its tests stay untouched and are the specification until plan 2 reaches parity.
- Calculated-question numbers cannot match Python's random generator: parity means same ranges, same count and determinism (same question number gives the same numbers).

## Review Focus
1. Names with XML or HTML special characters and accents (`Módulo <1> & "2"`) must give valid XML and restore with the same names. Tests in Tasks 5 and 6.
2. An empty course (no modules) and a module with no questions must still give a restorable `.mbz`, with no quiz for that module. Tests in Tasks 5 and 7.
3. Two modules with the same name and two questions with the same prompt must not clash on ids or names. Tests in Tasks 5 and 7.
4. A module with 120 questions keeps unique ids and quiz slots in question order. Test in Task 8.
5. A calculated question whose variable has `min == max`, or `items = 1`, must still restore and keep its dataset. Test in Task 7.

## File structure
```
Cargo.toml                                  workspace
crates/domain/src/{lib,course,question,error}.rs
crates/domain/src/calculated.rs             formula evaluator + seeded datasets
crates/application/src/{lib,course_plan}.rs
crates/infrastructure/src/{lib,course_toml}.rs
crates/infrastructure/src/mbz/{mod,ids,xml,package,backup_xml,course,section}.rs
crates/infrastructure/src/mbz/activity/{page,forum,assign,quiz,qbank}.rs
crates/infrastructure/src/mbz/{questions,gradebook}.rs
crates/infrastructure/examples/build_mbz.rs developer entry point
crates/infrastructure/tests/reference/      extracted reference backup (fixture)
scripts/moodle_oracle.sh                    restore | dump | compare
```

---

### Task 1: Workspace, repo rules and CI skeleton

**Files:**
- Create: `Cargo.toml`, `crates/{domain,application,infrastructure}/Cargo.toml`, each crate's `src/lib.rs`, `.github/workflows/rust.yml`
- Modify: `CLAUDE.md` (Rules and Status), `.gitignore` (add `target/`), `README.md`

**Interfaces:**
- Produces: three crates named `moodle-craft-domain`, `moodle-craft-application`, `moodle-craft-infrastructure` with the dependency direction above.

- [ ] **Step 1: Write the failing test.** In `crates/domain/src/lib.rs`: `#[test] fn should_expose_crate_name_when_built()` asserting `env!("CARGO_PKG_NAME") == "moodle-craft-domain"`.
- [ ] **Step 2: Run `cargo test --workspace`.** Expected: fails to build (no workspace yet).
- [ ] **Step 3: Create the workspace** (resolver 3, edition 2024, shared `[workspace.package]`), the three crates, `target/` in `.gitignore`. `.github/workflows/rust.yml` runs `cargo test --workspace` and `cargo clippy --workspace -- -D warnings` on ubuntu and windows.
- [ ] **Step 4: Update `CLAUDE.md`:** replace the Python-only rules with the Rust rules (Rust workspace, layers, test naming, Python kept as reference until plan 2 parity); Status points to this plan. Keep the Python rules in a "Reference implementation" line.
- [ ] **Step 5: Run `cargo test --workspace` and `cargo clippy --workspace -- -D warnings`.** Expected: pass.
- [ ] **Step 6: Commit** `chore: Rust workspace and rules`.

---

### Task 2: Domain model and `course.toml` loader

**Files:**
- Create: `crates/domain/src/{course,question,error}.rs`, `crates/infrastructure/src/course_toml.rs`
- Test: `crates/infrastructure/tests/course_toml.rs`, fixtures copied from `tests/fixtures/mini/` to `crates/infrastructure/tests/fixtures/mini/`

**Interfaces:**
- Produces (domain): `Course { name: String, total_points: f64, outcomes: Vec<String>, sources: Vec<Source>, modules: Vec<Module>, rubrics: Vec<Rubric>, questions: Vec<Question> }`; `Module { id, name, hours: u32, points: f64, exercise_points: f64, units: Vec<Unit> }`; `Unit { id, title, outcomes: Vec<String>, evidence_for: Vec<String> }`; `Rubric { id, name, module: String, criteria: Vec<Criterion> }`; `Criterion { name: String, points: f64 }`; `Source { id, file, version: String, status: SourceStatus }` with `enum SourceStatus { Current, Deprecated }`; `Check { source: String, place: String, fragment: String }`; `Question { n: u32, prompt, kind, answer, unit, criterion: String, checks: Vec<Check>, origin, approved_by, approval_date, model, proposed_on, input: String, body: QuestionBody }`; `enum QuestionBody { Essay, ShortAnswer { accept: Vec<String> }, MultipleChoice { options: Vec<String>, correct: usize /* 1-based */ }, TrueFalse { correct: bool }, Numerical { value: f64, tolerance: f64 }, Calculated { formula: String, variables: Vec<Variable>, decimals: u8, items: u32, tolerance: f64 } }`; `Variable { name: String, min: f64, max: f64 }`; `SpecError(pub String)` (Spanish message, implements `std::error::Error`).
- Produces (infrastructure): `pub fn load_course(path: &Path) -> Result<Course, SpecError>`, `pub fn parse_course(text: &str, base: &Path) -> Result<Course, SpecError>`.

- [ ] **Step 1: Write the failing tests** in `course_toml.rs`: port every test in `tests/test_spec.py` (names to snake_case, same assertions, same Spanish messages), including `should_parse_calculated_question`, `should_reject_calculated_with_undeclared_variable`, `should_reject_multiple_choice_when_correct_is_out_of_range`, `should_default_to_essay_when_no_accept_and_no_type`. Add `should_load_atlantica_example_when_file_is_valid` asserting 17 questions and `total_points == 15.0`.
- [ ] **Step 2: Run `cargo test -p moodle-craft-infrastructure --test course_toml`.** Expected: fails to compile.
- [ ] **Step 3: Implement the domain types** above (derive `Debug, Clone, PartialEq`) and `parse_course` with `toml_edit` deserialised by hand or `serde`; every validation of `Question` in `spec.py` (`_check_type`, `_check_calculated`, `_parse_variables`) becomes a `QuestionBody` constructor returning `Result<QuestionBody, SpecError>` in `domain::question`. Error messages are copied from `moodle_craft/spec.py`.
- [ ] **Step 4: Run the tests.** Expected: pass.
- [ ] **Step 5: Commit** `feat: domain model and course.toml loader`.

---

### Task 3: Calculated questions in the domain

**Files:**
- Create: `crates/domain/src/calculated.rs`
- Modify: `crates/domain/src/question.rs` (calls it for validation)
- Test: inside `calculated.rs`

**Interfaces:**
- Produces: `pub fn evaluate(formula: &str, values: &BTreeMap<String, f64>) -> Result<f64, String>`; `pub fn wildcards(text: &str) -> BTreeSet<String>`; `pub fn datasets(variables: &[Variable], decimals: u8, items: u32, seed: u32) -> Vec<BTreeMap<String, f64>>`.

- [ ] **Step 1: Write the failing tests,** a port of `tests/test_calculated.py`: `should_evaluate_arithmetic_with_wildcards` (`"{a} * {b} + 2 ** 2 / (1 + 1)"` with a=3, b=4 gives 14), `should_reject_function_calls_and_names`, `should_fail_when_dividing_by_zero` (message contains `divide entre cero`), `should_find_wildcards`, `should_generate_same_datasets_when_seed_repeats`, `should_keep_values_inside_range_and_decimals`. Add `should_give_one_dataset_when_min_equals_max` (Review Focus 5).
- [ ] **Step 2: Run `cargo test -p moodle-craft-domain`.** Expected: FAIL.
- [ ] **Step 3: Implement the three functions.** The evaluator is a small recursive-descent parser for numbers, `{variables}`, `+ - * / **` and parentheses (`**` right-associative, unary minus). The generator uses a self-contained SplitMix64 seeded with `seed`, scaling by `10^decimals` like `calculated.py`. Wire `QuestionBody::calculated` validation to them.
- [ ] **Step 4: Run the tests.** Expected: pass.
- [ ] **Step 5: Commit** `feat: calculated question formulas and datasets`.

---

### Task 4: Course plan (what the Moodle course contains)

**Files:**
- Create: `crates/application/src/course_plan.rs`
- Test: inside it

**Interfaces:**
- Consumes: `Course`, `Question` from `domain`.
- Produces: `pub struct CoursePlan { name: String, short_name: String, total_points: f64, sections: Vec<SectionPlan> }`; `SectionPlan { name: String, category: String, pages: Vec<String>, graded_items: Vec<GradedItem>, exercises: Option<Exercises>, quiz: Option<QuizPlan> }`; `GradedItem { name: String, max: f64, criteria: Vec<CriterionPlan> }`; `CriterionPlan { name: String, points: f64 }`; `Exercises { name: String, max: f64 }`; `QuizPlan { name: String, questions: Vec<Question> }`; `pub fn plan_course(course: &Course) -> CoursePlan`.

- [ ] **Step 1: Write the failing tests,** a port of `tests/test_moodle_course.py`: `should_sum_to_100_points_in_plan`, `should_create_one_section_per_module`, `should_create_one_rubric_per_deliverable_with_spec_points`, `should_keep_exercise_points_apart_from_rubric_points`, `should_create_one_quiz_per_module_with_its_questions`, `should_omit_quiz_when_module_has_no_questions`.
- [ ] **Step 2: Run `cargo test -p moodle-craft-application`.** Expected: FAIL.
- [ ] **Step 3: Implement `plan_course`** as a port of `moodle_craft/moodle_course.py` (pages are `"{unit.id} {unit.title}"`, quiz name `"Cuestionario {module.name}"`, rubric name `"Rúbrica {rubric.name}"`, the single-deliverable fallback `"Entregable {module.name}"`).
- [ ] **Step 4: Run the tests.** Expected: pass.
- [ ] **Step 5: Commit** `feat: course plan from the course model`.

---

### Task 5: Oracle script and the reference backup

**Files:**
- Create: `scripts/moodle_oracle.sh`, `crates/infrastructure/tests/reference/atlantica/` (the extracted tree of `moodle/build/course.mbz`), `crates/infrastructure/tests/reference/README.md`
- Modify: none

**Interfaces:**
- Produces: `scripts/moodle_oracle.sh restore FILE.mbz` prints the new course id; `scripts/moodle_oracle.sh dump COURSEID` prints normalised TSV rows (sections, activities by type and name, `question` qtype+name+text, `question_answers` answer+fraction, option tables of each question type, dataset definitions and item counts, `quiz` review fields, `quiz_slots` count, `grade_items` name+max, rubric criteria and levels), with ids, timestamps and course-specific names removed; `scripts/moodle_oracle.sh compare A B` exits 0 when `dump A` equals `dump B`. It reads `~/moodle-local/.env` and never prints credentials.

- [ ] **Step 1: Build the reference.** Run `MOODLE_DIR=$HOME/moodle-local moodle/build.sh examples/atlantica-studio/course.toml`, extract `moodle/build/course.mbz` into the reference folder, and write its README (how it was made, Moodle build, date).
- [ ] **Step 2: Write the oracle script** using `docker compose exec` with `php admin/cli/restore_backup.php --file=… --categoryid=1` for `restore` and `mariadb` queries for `dump`.
- [ ] **Step 3: Verify the oracle.** Run `restore` on the reference `.mbz` twice, then `compare` the two new course ids. Expected: exit 0 and a non-empty dump.
- [ ] **Step 4: Prove the oracle can fail.** Change one answer text in a copy of the reference, zip it, restore it and `compare` against the original. Expected: exit 1 with a visible diff. Delete the copy.
- [ ] **Step 5: Commit** `test: reference backup and Moodle oracle`.

---

### Task 6: Empty course package (skeleton)

**Files:**
- Create: `crates/infrastructure/src/mbz/{mod,ids,xml,package,backup_xml,course,section}.rs`, `crates/infrastructure/examples/build_mbz.rs`
- Test: `crates/infrastructure/tests/mbz_skeleton.rs`

**Interfaces:**
- Consumes: `CoursePlan` (Task 4).
- Produces: `pub fn write_mbz(plan: &CoursePlan, out: &Path) -> Result<(), MbzError>`; `pub fn mbz_bytes(plan: &CoursePlan) -> Result<Vec<u8>, MbzError>`; `mbz::xml::escape(&str) -> String`; `mbz::ids::Ids::next(&mut self) -> u32` (sequential, starts at 1). Same plan gives identical bytes (fixed zip timestamps, stable order). `examples/build_mbz.rs COURSE.toml OUT.mbz` is the developer entry point.

- [ ] **Step 1: Write the failing tests:** `should_contain_backup_manifest_and_course_files_when_plan_is_empty`, `should_write_one_section_per_module`, `should_escape_special_characters_in_names` (module `Módulo <1> & "2"`), `should_write_two_sections_when_modules_share_a_name`, `should_give_identical_bytes_when_built_twice`.
- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement the skeleton:** files `moodle_backup.xml`, `course/course.xml`, `sections/section_N/section.xml`, `roles.xml`, `users.xml`, `scales.xml`, `outcomes.xml`, `groups.xml`, `files.xml`, `badges.xml`, `completion.xml`, `grade_history.xml`, `gradebook.xml` (empty) copied from the reference with the course's values; `backup_version 2025100600`, `moodle_release 5.1`. Zip with deflate.
- [ ] **Step 4: Run the tests.** Expected: pass.
- [ ] **Step 5: Restore with the oracle.** Run `cargo run -p moodle-craft-infrastructure --example build_mbz -- tests/fixtures/mini/course.toml /tmp/s.mbz` then `scripts/moodle_oracle.sh restore /tmp/s.mbz`. Expected: restores without errors, sections present in `dump`. Fix until it does.
- [ ] **Step 6: Commit** `feat: .mbz skeleton that restores in Moodle 5.1`.

---

### Task 7: Pages, forum and the question bank

**Files:**
- Create: `crates/infrastructure/src/mbz/activity/{page,forum,qbank}.rs`, `crates/infrastructure/src/mbz/questions.rs`
- Modify: `mbz/mod.rs`, `mbz/section.rs` (activity list in each section and in `moodle_backup.xml`)
- Test: `crates/infrastructure/tests/mbz_questions.rs`

**Interfaces:**
- Consumes: `SectionPlan.pages`, `SectionPlan.quiz.questions`, `QuestionBody`.
- Produces: `questions::write_questions_xml(categories: &[CategoryPlan]) -> String` where `CategoryPlan { name: String, parent_path: Vec<String>, questions: Vec<Question> }`; one category per unit under a root named after the course, as the XML import produces (`$course$/top/<course>/<unit>`); question names `P{n}`.

- [ ] **Step 1: Write the failing tests:** `should_write_one_page_activity_per_unit`; `should_write_question_bank_with_one_category_per_unit`; `should_write_essay_and_short_answer_in_backup_format` (answers, `usecase 0`, graderinfo); `should_escape_html_characters_in_prompt` (`¿a < b & "c" > d?`); `should_not_clash_when_two_questions_share_a_prompt`; `should_write_empty_bank_when_course_has_no_questions`.
- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement pages, forum "Avisos" and the course question bank** (module `qbank`, default bank "Banco de preguntas de curso …") and the essay and short-answer question types in `questions.xml`, modelled on the reference.
- [ ] **Step 4: Run the tests.** Expected: pass.
- [ ] **Step 5: Restore and compare.** Restore the Rust `.mbz` of the Atlantica example restricted to essay and short-answer questions, and `compare` its dump with the dump of the Python-built course for the same rows. Expected: the question rows match.
- [ ] **Step 6: Commit** `feat: pages, forum and essay/short-answer question bank in the .mbz`.

---

### Task 8: Remaining question types and calculated datasets

**Files:**
- Modify: `crates/infrastructure/src/mbz/questions.rs`
- Test: `crates/infrastructure/tests/mbz_questions.rs`

**Interfaces:**
- Consumes: `QuestionBody::{MultipleChoice, TrueFalse, Numerical, Calculated}`, `domain::calculated::datasets`.

- [ ] **Step 1: Write the failing tests:** `should_write_multiple_choice_with_one_full_credit_answer`, `should_write_true_false_with_the_right_value_at_full_credit`, `should_write_numerical_with_tolerance`, `should_write_calculated_with_formula_and_dataset_per_variable`, `should_write_calculated_when_min_equals_max_and_one_item` (Review Focus 5), `should_give_same_numbers_when_built_twice`.
- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement the four question types** in backup format (their option tables, `question_numerical` units/options, calculated `dataset_definitions` with `itemcount`).
- [ ] **Step 4: Run the tests.** Expected: pass.
- [ ] **Step 5: Restore and compare with the Atlantica example's 17 questions.** `dump` of the Rust-built course equals the Python-built course on question types, answers, tolerances and dataset counts. Open the calculated question's preview once in Moodle and answer a computed value; expected: correct.
- [ ] **Step 6: Commit** `feat: multiple choice, true/false, numerical and calculated in the .mbz`.

---

### Task 9: Quizzes

**Files:**
- Create: `crates/infrastructure/src/mbz/activity/quiz.rs`
- Test: `crates/infrastructure/tests/mbz_quiz.rs`

**Interfaces:**
- Consumes: `SectionPlan.quiz` and the question ids from Task 7.
- Produces: one quiz activity per section with a quiz: grade 0, unlimited attempts, deferred feedback, review options after the attempt = marks and correctness only (`reviewattempt`, `reviewcorrectness`, `reviewmarks` = `4096`; `reviewspecificfeedback`, `reviewgeneralfeedback`, `reviewrightanswer`, `reviewoverallfeedback` = `0`), slots in question order.

- [ ] **Step 1: Write the failing tests:** `should_write_review_options_that_hide_answers`, `should_write_one_slot_per_question_in_order`, `should_write_no_quiz_when_module_has_no_questions`, `should_keep_unique_ids_and_slot_order_with_120_questions` (Review Focus 4).
- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement `quiz.rs`** (`quiz.xml`, `module.xml`, question instances and slots) modelled on `activities/quiz_*` of the reference.
- [ ] **Step 4: Run the tests.** Expected: pass.
- [ ] **Step 5: Restore and compare.** Restore, then `compare` against the Python-built course on `quiz` and `quiz_slots`. As a student (a throwaway user matriculated in the restored course, deleted afterwards) attempt the quiz in Playwright; expected: marks and correctness shown, no right answer and no sources.
- [ ] **Step 6: Commit** `feat: practice quiz per module in the .mbz`.

---

### Task 10: Assignments with rubrics, and the gradebook

**Files:**
- Create: `crates/infrastructure/src/mbz/activity/assign.rs`, `crates/infrastructure/src/mbz/gradebook.rs`
- Modify: `mbz/section.rs`
- Test: `crates/infrastructure/tests/mbz_gradebook.rs`

**Interfaces:**
- Consumes: `SectionPlan.graded_items`, `.exercises`, `CoursePlan.total_points`.
- Produces: one `assign` per graded item with its rubric (levels `No cumple` 0, `Parcial` half, `Cumple` full), one manual grade item for exercises, grade categories named after each module, aggregation "natural/sum" with category totals at zero extra credit, and course total equal to `total_points`.

- [ ] **Step 1: Write the failing tests:** `should_write_one_rubric_criterion_per_plan_criterion_with_three_levels`, `should_write_exercises_as_manual_grade_item`, `should_make_course_total_equal_total_points` (sums the `grademax` of the non-category items in `gradebook.xml`), `should_write_no_gradebook_items_when_course_has_no_modules`.
- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement `assign.rs` and `gradebook.rs`** modelled on `activities/assign_*` and `gradebook.xml` of the reference.
- [ ] **Step 4: Run the tests.** Expected: pass.
- [ ] **Step 5: Restore and compare.** `compare` against the Python-built course on `grade_items` and rubric rows. Then `php admin/cli/…` is not needed: read the course total from `dump`; expected `15` for the Atlantica example.
- [ ] **Step 6: Commit** `feat: assignments, rubrics and gradebook in the .mbz`.

---

### Task 11: Whole-course parity and handoff

**Files:**
- Create: `crates/infrastructure/tests/atlantica_mbz.rs` (ignored by default; needs Moodle), `docs/RUST-STATUS.md`
- Modify: `CLAUDE.md` (status), `docs/PILOT.md` (criterion 1)

- [ ] **Step 1: Write the ignored integration test** `should_restore_and_match_python_built_course_when_built_from_atlantica` that runs the example, the oracle `restore` and `compare`, and fails on any diff. Run with `cargo test -- --ignored`.
- [ ] **Step 2: Run it.** Expected: pass; fix any remaining diff in the writer, not the test.
- [ ] **Step 3: Write `docs/RUST-STATUS.md`:** what is done, what plans 2 to 4 cover, how to run the oracle, known differences from the Python build (calculated numbers).
- [ ] **Step 4: Run `cargo test --workspace`, `cargo clippy --workspace -- -D warnings` and `python3 -m unittest discover -s tests`.** Expected: all green.
- [ ] **Step 5: Commit** `docs: Rust foundation status`.
