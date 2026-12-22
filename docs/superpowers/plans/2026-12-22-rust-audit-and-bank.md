# Rust audit, proposals and Moodle XML bank: implementation plan (plan 2)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Port everything the Python tool does apart from the `.mbz` (already in Rust) and the PPTX/PDF/DOCX readers: `validate`, source checks, audit `report`, `approve`, `new-question` and the Moodle XML `bank`, plus a small command line to run them, so the Python code can be deleted once plan 3 lands.

**Architecture:** Domain gains `Issue`. Application gains pure use cases (`validate_points`, `validate_traceability`, `verify_questions`, `coverage`, `audit_report`, `check_proposal`) that read sources through a `SourceReader` port. Infrastructure gains the plain-text source reader (articles and pages), the proposal file (read, write, approve with rollback), the Moodle XML writer and an example binary `craft`.

**Tech Stack:** Rust 2024 workspace as in plan 1, same crates (`toml`, `tar`, `flate2`); no new dependency (XML is written by hand with the existing `xml` helpers).

**Spec:** `docs/superpowers/specs/2026-12-22-rust-desktop-design.md` (sections 6.1, 6.5). Reference behaviour: `moodle_craft/{validate,sources,report,proposals,moodle_xml,cli}.py` and their tests under `tests/`.

## Global Constraints

- All names in English; only text a teacher reads (issue messages, report, CLI output) is Spanish, **byte for byte the same messages as the Python tool** (codes `P001 P002 T001 T002 T003 T004 V001..V009`).
- Dependencies point inward: domain <- application <- infrastructure. No I/O outside infrastructure. Tests `should_x_when_y`; fakes only for the `SourceReader` port.
- `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` stay green on ubuntu and windows CI. `.gitattributes` keeps LF.
- Points tolerance `0.01`; `MIN_FRAGMENT = 6` characters after normalisation.
- Source places: article `12` (`**Art. 12.**`), page `p3` (form feed), slide `s5` (plan 3). A `.pptx`, `.pdf` or `.docx` source must say clearly it is not readable yet (plan 3), never crash or pass silently.
- Python stays untouched and is the oracle: `python3 -m unittest discover -s tests` must stay at 126 OK.
- Calculated datasets differ from Python by design (plan 1); everything else in the bank and report must match.

## Review Focus

- A source saved with CRLF line endings or a UTF-8 BOM (Word and Notepad do this): articles and pages must still be found and fragments must still match. Pinned in Task 2.
- A proposal text with quotes, backslashes, newlines, tabs or a DEL/control character: `approve` must write TOML that `load_course` reads back identical (Python's JSON escaping leaves DEL raw, which TOML forbids). Pinned in Task 5.
- `approve` interrupted or failing half-way: the course file must be byte-identical to before, and the proposal must not say `approved`. Pinned in Task 5.
- A course whose `course.toml` ends without a trailing newline, or already has questions with `\r\n`: the appended block must still parse. Pinned in Task 5.
- Out-of-range numbers in `course.toml` (`n = 5000000000`, `decimals = 300`, `hours = -1`, `nan`): a Spanish error, never a silent wrap. Pinned in Task 1.

---

### Task 1: Harden the course loader numbers (deferred minors of plan 1)

**Files:**
- Modify: `crates/infrastructure/src/course_toml.rs` (functions `number`, `optional_number`, `parse_question`, `parse_module` around lines 31-170)
- Test: `crates/infrastructure/tests/course_toml.rs`

**Interfaces:**
- Consumes: `parse_course(source: &str, base: &Path) -> Result<Course, SpecError>` and the existing tests' helpers.
- Produces: unchanged signatures; new error cases only.

- [ ] **Step 1: Write failing tests** in `tests/course_toml.rs`, each building a minimal course with one bad value and asserting `parse_course` returns `Err` whose message names the field and the question or module: `should_reject_question_number_when_it_does_not_fit_in_u32` (`n = 5000000000`), `should_reject_hours_when_negative_or_fractional` (`hours = -1`, `hours = 1.5`), `should_reject_decimals_and_items_when_fractional_or_huge` (`decimals = 1.5`, `items = 1e12`), `should_reject_nan_and_inf_when_used_as_a_number` (`value = nan`, `tolerance = inf`).
- [ ] **Step 2:** Run `cargo test -p moodle-craft-infrastructure --test course_toml`. Expected: the four new tests FAIL (accepted or wrapped silently).
- [ ] **Step 3: Implement** a helper `whole(table, key, where_, min, max) -> Result<i64, SpecError>` that accepts a TOML integer or a float with no fractional part inside `[min, max]`, and make `number` reject non-finite values. Use it for `n` (1..=u32::MAX), `hours` (0..=u32::MAX), `decimals` (0..=6 only after the body validation says so; here just no wrapping: `i64` range), `items` (same). Messages in Spanish, same style as the existing ones (`En la pregunta 3, «n» ...`).
- [ ] **Step 4:** Run the whole suite. Expected: all PASS, clippy clean.
- [ ] **Step 5: Commit** `fix: reject out-of-range and non-finite numbers in course.toml`.

### Task 2: Plain-text source reader and the `SourceReader` port

**Files:**
- Create: `crates/application/src/sources.rs` (port, `normalize`, `label`)
- Create: `crates/infrastructure/src/sources.rs` (`FileSources`)
- Modify: `crates/application/src/lib.rs`, `crates/infrastructure/src/lib.rs` (exports)
- Test: `crates/infrastructure/tests/sources.rs` (new), unit tests in `crates/application/src/sources.rs`
- Fixtures: reuse `crates/infrastructure/tests/fixtures/mini/sources/` (copy of `tests/fixtures/mini/sources`)

**Interfaces:**
- Produces (application):
  - `pub trait SourceReader { fn read(&self, file: &str) -> Result<Vec<(String, String)>, SpecError>; }` — places in document order, `(locator, text)`; `file` is `Source::file` as written in the course; an unreadable file is `Err(SpecError)` with a Spanish message.
  - `pub fn normalize(text: &str) -> String` (NFC-insensitive is **not** needed: the Rust side has no NFC crate, so compare after stripping `*` and `_`, collapsing all whitespace runs including NBSP and CR to one space, lowercasing; canonically composed and decomposed accents must still match, so implement the composition of the Spanish accents `áéíóúüñ` and their uppercase manually, documented as the supported set).
  - `pub fn label(locator: &str) -> String` (`12` → `art. 12`, `p3` → `pág. 3`, `s5` → `diapositiva 5`).
  - `pub fn place_label` already exists in `feedback.rs`: make `label` the single implementation and have `place_label` call it, or delete one (no duplicate).
- Produces (infrastructure): `pub struct FileSources { pub base: PathBuf }` implementing `SourceReader`; `parse_places(text: &str) -> Vec<(String, String)>` public for tests.

- [ ] **Step 1: Write failing tests.** Application unit tests: `should_strip_bold_and_collapse_whitespace_and_lowercase_when_normalising`, `should_match_composed_and_decomposed_accents_when_normalising` (`"canción"` precomposed vs `"cancio\u{301}n"`), `should_label_places_when_article_page_or_slide`. Infrastructure tests (Python `test_sources.py` equivalents): `should_key_articles_by_number_when_loading_source`, `should_support_lettered_articles` (`**Art. 12a.**`), `should_split_pages_by_form_feed_when_no_articles`, `should_find_articles_when_file_has_crlf_and_bom`, `should_fail_with_spanish_message_when_file_is_missing`, `should_say_format_is_not_supported_yet_when_file_is_pptx_pdf_or_docx` (message contains the extension and `todavía`).
- [ ] **Step 2:** Run `cargo test --workspace`. Expected: FAIL (items undefined).
- [ ] **Step 3: Implement.** Article regex semantics of Python `_ARTICLE` (`\*\*Art\. (\d+[a-z]?)\.[^*]*\*\*(.*?)(?=\n\n\*\*Art\.|\Z)`) by hand (no `regex` crate): read the file as UTF-8, strip a leading BOM, replace `\r\n` with `\n`, then scan. Articles win over pages; pages only if the text has a form feed and no articles; pages keep `p<index>` with the index counted over all form-feed chunks, empty chunks skipped, as Python does.
- [ ] **Step 4:** Run the whole suite. Expected: PASS.
- [ ] **Step 5: Commit** `feat: source reader port and plain-text articles and pages`.

### Task 3: Validation and source checks

**Files:**
- Modify: `crates/domain/src/lib.rs` (export `Issue`, `Level`); create `crates/domain/src/issue.rs`
- Create: `crates/application/src/validate.rs`, `crates/application/src/verify.rs`
- Test: unit tests inside both files (course built in memory; fake `SourceReader` backed by a `BTreeMap`)

**Interfaces:**
- Produces (domain): `pub enum Level { Error, Warning }`; `pub struct Issue { pub level: Level, pub code: &'static str, pub message: String, pub reference: String }` (`reference` is `course`, `rubric:r1`, `question:3`, `outcome:X`, `source:id`).
- Produces (application): `pub fn validate_points(&Course) -> Vec<Issue>` (P001, P002), `pub fn validate_traceability(&Course) -> Vec<Issue>` (T001..T004), `pub fn verify_questions(&Course, &dyn SourceReader) -> Vec<Issue>` (V001..V009), `pub fn coverage(&Course, &dyn SourceReader) -> Vec<(String, Vec<String>)>` (source id, places no question cites; sources that cannot be read are skipped, in course order), `pub fn all_issues(&Course, &dyn SourceReader) -> Vec<Issue>` (points, then traceability, then sources: the Python order).
- Consumes: `Course`, `Question.checks`, `Source.status`, `normalize`, `label` (Task 2).

- [ ] **Step 1: Write failing tests** ported one for one from `tests/test_validate.py` and `tests/test_sources.py` (names `should_report_p001_when_module_points_do_not_sum_to_total`, `should_report_t004_when_a_criterion_name_repeats_across_rubrics`, `should_report_v003_when_fragment_is_not_in_the_place`, `should_warn_v007_when_fragment_is_too_short`, `should_report_v005_when_absent_question_appears_in_any_source`, `should_search_absent_fragment_literally_not_as_regex`, `should_report_v006_when_normal_question_cites_a_deprecated_source`, `should_report_v009_...`, `should_warn_v008_when_source_has_no_places`, `should_list_places_without_questions_in_coverage`, and the rest). Assert exact Spanish messages for each code with the numbers formatted as `{:g}` in Python (`99`, `0.5`): add a `fmt_g(f64) -> String` helper in application reproducing `%g` for the values that occur (integers without `.0`, otherwise shortest decimal) and test it (`should_format_numbers_like_python_g`).
- [ ] **Step 2:** Run `cargo test -p moodle-craft-application`. Expected: FAIL.
- [ ] **Step 3: Implement** both modules following the Python control flow and message text.
- [ ] **Step 4:** Run `cargo test --workspace && cargo clippy --workspace --all-targets -- -D warnings`. Expected: PASS.
- [ ] **Step 5: Commit** `feat: validate points, traceability and source checks`.

### Task 4: Audit report and Moodle XML bank

**Files:**
- Create: `crates/application/src/report.rs`, `crates/infrastructure/src/moodle_xml.rs`
- Modify: lib exports
- Test: unit tests in `report.rs`; `crates/infrastructure/tests/moodle_xml.rs`
- Reference output: `crates/infrastructure/tests/reference/python-bank-mini.xml` and `python-report-mini.md`, produced once by the Python tool on `tests/fixtures/mini` (committed; the README in that folder says how)

**Interfaces:**
- Produces: `pub fn audit_report(course: &Course, issues: &[Issue], coverage: &[(String, Vec<String>)], sources: &dyn SourceReader) -> String` (Spanish Markdown, same sections and wording as `report.py`: title, `## Incidencias` errors first, `## Preguntas`, `## Apartados sin preguntas`, `**Resumen:**` line; the cited fragment bold-highlighted in the full cited place; worked example for calculated questions with the Rust dataset). `pub fn bank_xml(questions: &[Question], root_category: &str) -> String` (category per unit `$course$/top/<course>/<unit>`, one question per type as `moodle_xml.py`; text escaping with the existing `xml` helpers, teacher text HTML-escaped as in plan 1).
- Consumes: Task 3 (`Issue`, `coverage`), plan 1 `datasets`, `evaluate`, `general_feedback`.

- [ ] **Step 1: Write failing tests** ported from `tests/test_report.py` and `tests/test_moodle_xml.py` (same names in snake case, e.g. `should_bold_the_cited_fragment_inside_the_article`, `should_bold_fragment_when_case_and_spacing_differ`, `should_show_errors_first_and_summary_last`, `should_create_one_category_per_unit`, `should_produce_well_formed_xml_when_text_has_special_characters`, `should_give_same_numbers_when_bank_is_built_twice`). Add `should_match_python_bank_except_dataset_values_when_built_from_mini` and `should_match_python_report_except_worked_example_when_built_from_mini`: compare against the committed reference after masking `<value>…</value>` of dataset items and the `Ejemplo con …` line.
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3: Implement** both; the highlight matches the fragment the way `verify_questions` does (case, whitespace, bold markers), first occurrence only.
- [ ] **Step 4:** Run the whole suite and clippy. Expected: PASS.
- [ ] **Step 5: Commit** `feat: audit report and Moodle XML question bank`.

### Task 5: Proposals: template, check and approve

**Files:**
- Create: `crates/application/src/proposal.rs`, `crates/infrastructure/src/proposals.rs`
- Modify: `crates/infrastructure/src/course_toml.rs` only to expose `parse_question` and `require` helpers already needed
- Test: unit tests in `proposal.rs`; `crates/infrastructure/tests/proposals.rs`

**Interfaces:**
- Produces (application): `pub struct Proposal { pub id: String, pub question: Question, pub model: String, pub date: String, pub input: String, pub status: String }`; `pub fn check_proposal(course: &Course, proposal: &Proposal, approver: &str, date: &str, sources: &dyn SourceReader) -> Result<Question, SpecError>` (status must be `proposed`; question number not in use; candidate course has no `error` issue whose reference is `question:<n>` from `verify_questions` or `validate_traceability`; returns the question with approver, approval date, model, proposed-on and input filled; messages as `proposals.py`).
- Produces (infrastructure): `pub fn load_proposal(path: &Path) -> Result<Proposal, SpecError>`; `pub fn approve(course_path: &Path, proposal_path: &Path, approver: &str, date: &str) -> Result<(), SpecError>` (loads course, checks, appends `question_toml(&Question) -> String`, rewrites `status = "approved"`, and restores the original course bytes if the second write fails); `pub fn question_toml(q: &Question) -> String` (TOML basic strings, escaping `\\ \" \n \r \t` and every other control character including DEL as `\uXXXX`, floats keep a `.0`); `pub fn proposal_template(course: &Course, id: &str, today: &str) -> String` (same template text and comments as `cli.py`'s `TEMPLATE`, next free `n`, first unit and criterion), and `new_question(course_path, out_dir, id, today) -> Result<PathBuf, SpecError>` (fails if the file exists).

- [ ] **Step 1: Write failing tests** ported from `tests/test_proposals.py` and the `new-question` tests of `test_cli.py`, plus the Review Focus ones: `should_write_toml_that_loads_back_identical_when_text_has_quotes_backslashes_newlines_tabs_and_del` (round trip through `parse_course`), `should_append_a_parsable_block_when_course_file_has_no_trailing_newline`, `should_leave_course_byte_identical_when_proposal_cannot_be_marked_approved` (make the proposal read-only, assert on Unix with `#[cfg(unix)]`; on Windows use a directory in its place), `should_refuse_to_approve_twice`, `should_reject_when_question_number_exists`, `should_keep_calculated_fields_when_approving`, `should_create_template_that_load_proposal_can_read`.
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3: Implement.** Append by text (keeps the teacher's comments and order; no `toml_edit`).
- [ ] **Step 4:** Run the whole suite and clippy. Expected: PASS.
- [ ] **Step 5: Commit** `feat: proposals, template and approval with rollback`.

### Task 6: `craft` command line, parity against Python, docs

**Files:**
- Create: `crates/infrastructure/examples/craft.rs`
- Create: `crates/infrastructure/tests/parity.rs` (ignored by default? no: runs on mini; the Atlantica case is `#[ignore]` only if it needs files outside the repo)
- Modify: `docs/RUST-STATUS.md`, `CLAUDE.md` status line, `docs/WORKFLOW.md` (commands `cargo run -p moodle-craft-infrastructure --example craft -- <command>`)

**Interfaces:**
- Produces: `craft validate COURSE.toml` (prints `ERROR|WARNING CODE (ref): message` per issue, then `N error(es), M aviso(s).`, exit 1 if errors), `craft bank COURSE --out F`, `craft report COURSE --out F`, `craft approve COURSE PROPOSAL --by NAME [--date D]`, `craft new-question COURSE --id ID --out DIR`, `craft mbz COURSE --out F`; a spec error prints `ERROR: <message>` to stderr and exits 1; bad usage exits 2. Same output text as `cli.py`.
- Consumes: Tasks 1-5 and `mbz_bytes` from plan 1.

- [ ] **Step 1: Write failing tests** `should_print_same_validate_output_as_python_when_run_on_mini_and_atlantica` (run the Python CLI and the Rust example through `std::process::Command`, compare stdout and exit code; skip with a printed note when `python3` is not on PATH), `should_exit_1_with_error_line_when_course_is_unreadable`, `should_exit_2_when_usage_is_wrong`, `should_write_report_and_bank_files_when_asked`.
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3: Implement** `craft.rs` with a hand-written argument loop (no `clap`).
- [ ] **Step 4:** Run `cargo test --workspace`, clippy, and `python3 -m unittest discover -s tests` (126 OK). Then run the oracle test on Atlantica end to end: `craft validate`, `craft report`, `craft bank`, `craft mbz` on `examples/atlantica-studio/course.toml` and `cargo test -p moodle-craft-infrastructure -- --ignored`. Expected: PASS and outputs equal to Python's except calculated numbers.
- [ ] **Step 5: Update docs** (status: plan 2 done; what is still Python-only: PPTX reader, `moodle-spec` JSON and the PHP builder, which plan 4 retires) and commit `feat: craft command line and parity with the Python audit`.
