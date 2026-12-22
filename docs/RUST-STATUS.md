# Rust foundation: status

Plan 1 (`docs/superpowers/plans/2026-12-22-rust-foundation-and-mbz.md`) is done on branch `rust-foundation`.

## What works
- `course.toml` is read into a domain model (`crates/domain`) with the same checks and Spanish messages as the Python tool, including the calculated-question formulas and datasets.
- The course plan (sections, pages, rubrics, exercises, quizzes) comes from the model (`crates/application`).
- `crates/infrastructure` writes a Moodle 5.1 `.mbz` from a course plan: general section with the announcements forum and the question bank, one section per module with a page per unit, the six question types (essay, short answer, multiple choice, true/false, numerical, calculated), one ungraded practice quiz per module, one assignment with a rubric per graded item, and the gradebook.
- The same course always gives the same bytes.
- **Parity check:** the Atlantica example, built by Rust and restored in a local Moodle 5.1, gives the same rows as the Python + PHP build (`scripts/moodle_oracle.sh compare`): sections, activities, question categories, questions, answers, options, dataset definitions, quizzes, slots, grade items, grade categories and rubrics.

## How to run it
- Build a package: `cargo run -p moodle-craft-infrastructure --example build_mbz -- COURSE.toml OUT.mbz`.
- Needs the local Moodle (`~/moodle-local`, docker): `scripts/moodle_oracle.sh restore OUT.mbz` prints the new course id; `dump ID` prints normalised rows; `compare A B` shows the difference between two courses (exit 1 when they differ); `delete ID` removes a course.
- The whole-course parity test is ignored by default because it needs Moodle: `cargo test -p moodle-craft-infrastructure -- --ignored`.

## Known differences from the Python build
- **Calculated numbers.** Both builds give each question the same ranges, decimals and item count, and the same build always gives the same numbers, but the numbers themselves differ (different random generator). The oracle compares counts, not values.
- **Teacher text is HTML-escaped.** A prompt, model answer or feedback with `&`, `<` or `>` shows as typed. The Python build stored it raw.
- **A source status other than `current` or `deprecated`** is an error when the file is loaded (Python accepted any text).
- **Totals.** The course and category totals in Moodle are the sum of the graded items, not `total_points`.
- A `.mbz` of Moodle 5.1 is a gzip-compressed **tar**, not a zip.

## What is not done (plans 2 to 4)
- **Plan 2, core port:** the audit (`validate`, `report`, `approve`, `new-question`, source checks) and the Moodle XML bank. The Python tool stays the reference until then.
- **Plan 3, source readers:** PDF (pages), PPTX (slides), DOCX and plain text.
- **Plan 4, desktop window:** egui app for Windows and Linux, packaging.
- Not tried: restoring in the university's Moodle; a student attempt on the Rust-built quiz in the browser (the quiz rows equal the Python-built course, which was tried).
