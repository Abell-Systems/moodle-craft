# Rust desktop window and packaging: implementation plan (plan 4)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** a native window (Windows and Linux, one executable) in which the professor opens a course, sees whether it is sound, reads each question next to the highlighted passage that backs it, approves proposed questions, and builds `course.mbz` plus the audit report, with no terminal.

**Architecture:** new crate `crates/desktop` (the only `main`). `model.rs` is a headless `Session` that calls `infrastructure`/`application` and returns plain view structs with Spanish text; `ui.rs` draws them with egui and holds no logic. Everything is tested through `Session` against real files in temp folders; the UI gets only smoke tests. Slow work (reading sources) runs on a worker thread so the window never freezes.

**Tech Stack:** `eframe`/`egui` (glow backend), `rfd` for the file dialogs (portal backend on Linux, so no GTK needed at build), `egui_kittest` for UI smoke tests if it builds on both systems. No network at run time.

**Spec:** `docs/superpowers/specs/2026-12-22-rust-desktop-design.md` (6.3 What the window does, 7 What is left). First version, my calls: **the window reads, reviews and builds; it does not edit the course structure or write questions by form.** Valentín still creates `course.toml` and `proposals/*.toml` (with `craft new-question`); forms are plan 5. Open points for Valentín are at the end of this plan.

## Global Constraints

- All names in English; everything the professor reads in the window is Spanish, short, and says what to do next, never a Rust error or a TOML term (a `SpecError` already is Spanish; unknown errors become "No se ha podido … : motivo").
- Dependencies point inward: `desktop` -> `infrastructure` -> `application` -> `domain`. `model.rs` has no egui types. `application` and `domain` get no new crate.
- The window never panics on bad input and never blocks on file reading: a broken course shows its errors in the window.
- Nothing enters `course.toml` without an approver's name typed by a person; `Session::approve` calls `infrastructure::approve` unchanged.
- Build output goes to `<course folder>/build/` (`course.mbz`, `report.md`), written atomically (`.tmp` then rename); a build with validation **errors** writes nothing.
- `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` stay green on ubuntu and windows CI; Python stays at 126 OK until Task 7. Output of `craft` is unchanged.
- Tests `should_x_when_y`; fixtures are real files in temp folders (copies of `tests/fixtures/mini`); mock nothing.

## Review Focus

- Windows: a course path with spaces, accents or a OneDrive folder; no console window behind the app (`windows_subsystem = "windows"` in release); the `.mbz` opens in Moodle (oracle test still passes). Pinned in Tasks 1 and 6.
- A 300-page PDF or a huge deck on open: the window must stay responsive and say "Leyendo fuentes…". Pinned in Task 2.
- `course.toml` or a proposal edited outside while the window is open: every action re-reads the files; approving a stale proposal gives the same Spanish message as `craft approve` and changes nothing. Pinned in Task 4.
- Building when the course has errors, when `build/` already holds an older build, or when the folder is read-only: clear Spanish message, old build intact. Pinned in Task 5.
- Spanish text in the default egui fonts (`ñ`, `¿`, `€`, `≥`, `·`) and a 1366x768 screen at 150 % scale: nothing clipped or shown as a box. Pinned in Task 1 (smoke) and checked by eye in Task 6.

---

### Task 1: `desktop` crate, `Session::open` and the Curso tab

**Files:**
- Modify: `Cargo.toml` (workspace member `crates/desktop`), `.github/workflows/rust.yml` (Linux needs no extra package if the build passes; if not, add the `apt` line the failure names)
- Create: `crates/desktop/Cargo.toml` (binary `moodle-craft`), `src/main.rs`, `src/model.rs`, `src/ui.rs`, `tests/session.rs`
- Reuse: copy of `crates/infrastructure/tests/fixtures/mini` (tests read it by path from the infrastructure crate, as `tests/cli.rs` does)

**Interfaces:**
- Produces (`model.rs`):
  - `pub struct Session` holding `course_path: PathBuf`, `course: Course`, `issues: Vec<Issue>`.
  - `Session::open(course_toml: &Path) -> Result<Session, String>` (error is the Spanish text of `SpecError`, prefixed `No se puede abrir el curso: `). It runs `all_issues` with `FileSources` but this call is the slow one only when sources are huge, so `open` takes a `bool read_sources`: `false` runs only the checks that need no source (points and traceability) and is what the UI calls first.
  - `Session::summary(&self) -> CourseSummary { name: String, total_points: String, modules: Vec<ModuleRow{ name, points: String, hours: String, units: usize }>, errors: usize, warnings: usize }`
  - `Session::issues(&self) -> Vec<IssueRow { level: Level, text: String /* "V003 (pregunta 1): …" */ }>`, errors first.
- Produces (`main.rs`): window "Moodle Craft", 1000x700, opens the course given as first argument or shows "Abrir curso…" (rfd dialog filtered to `course.toml`); error banner when opening fails.
- Consumes: `moodle_craft_infrastructure::{load_course, FileSources}`, `moodle_craft_application::{all_issues, Level}`.

- [ ] **Step 1: Write failing tests** in `tests/session.rs`: `should_open_the_mini_course_and_summarise_its_modules`, `should_list_errors_first_in_the_issue_rows`, `should_say_in_spanish_why_a_missing_course_cannot_be_opened`, `should_open_a_course_in_a_folder_with_spaces_and_accents` (copy mini into `curso ñandú/`). Add `crates/desktop/tests/ui_smoke.rs` with `should_draw_the_curso_tab_without_panicking_and_show_the_course_name` using `egui_kittest` (if it does not build on both systems, drop this test and record a ledger ruling; keep a plain `egui::Context::run` frame instead).
- [ ] **Step 2:** `cargo test -p moodle-craft-desktop`. Expected: FAIL (crate missing).
- [ ] **Step 3: Implement** the crate, `Session::open`, `summary`, `issues`, and `ui.rs::draw(&mut App, &egui::Context)` with the Curso tab (name, points total with a green/red mark, module table, issue list). Tabs are a top `selectable_label` row: Curso, Fuentes, Preguntas, Revisión, Construir (the last four show "Próximamente" until their tasks).
- [ ] **Step 4:** `cargo test --workspace`, clippy; run the app on this machine (`DISPLAY` is set) with the mini course and take a screenshot (`import -window root` or the harness) to check the fonts. Push and confirm both CI jobs compile `desktop` (this is the spike: if `eframe` fails on Windows or Linux CI, rule in the ledger and switch backend feature, e.g. `wgpu` for `glow`).
- [ ] **Step 5: Commit** `feat: desktop window with the Curso tab`.

### Task 2: Fuentes tab

**Files:** Modify `model.rs`, `ui.rs`; Test `tests/session.rs`.

**Interfaces:**
- Produces: `Session::sources(&self) -> Vec<SourceRow { id, file, status: String /* "vigente"/"derogada" */, note: Option<String>, outcome: Result<Vec<PlaceRow { label: String /* "Pág. 3" */, preview: String /* first 120 chars */ }>, String> }>` (reads every source; an unreadable one is `Err(reason)` in Spanish). Plus `Session::sources_in_background(&self) -> std::sync::mpsc::Receiver<Vec<SourceRow>>` (spawns one thread that clones the course path and base folder, never touches egui).
- Consumes: `FileSources`, `SourceReader::{read, note}`, `place_label`.

- [ ] **Step 1: Write failing tests:** `should_list_the_places_of_each_source_with_their_labels` (mini: `Art. 1…3`), `should_carry_the_extraction_note_of_a_pdf_source`, `should_report_an_unreadable_source_as_its_reason_not_a_crash` (declares `x.pdf` that is not a pdf), `should_deliver_sources_through_the_background_channel`.
- [ ] **Step 2:** run. Expected: FAIL.
- [ ] **Step 3: Implement.** UI: on first view of the tab start the worker, show a spinner and "Leyendo fuentes…" until the receiver delivers, then a collapsible list per source; unreadable sources in red with the reason; the PDF note in grey.
- [ ] **Step 4:** `cargo test --workspace`, clippy. Expected: PASS.
- [ ] **Step 5: Commit** `feat: Fuentes tab`.

### Task 3: Preguntas tab with the highlighted passage

**Files:** Modify `crates/application/src/report.rs` (expose `pub fn locate(article: &str, fragment: &str) -> Option<std::ops::Range<usize>>`, byte range in the **composed** text, and make `highlight` use it), `crates/application/src/lib.rs`, `model.rs`, `ui.rs`; Test: unit tests in `report.rs`, `tests/session.rs`.

**Interfaces:**
- Produces (`application`): `locate` as above, same matching as the check (case, spaces, bold markers); `None` when absent. The report output stays byte-identical (parity tests).
- Produces (`model.rs`): `QuestionFilter { unit: Option<String>, kind: Option<String>, text: String }`; `Session::questions(&self, f: &QuestionFilter) -> Vec<QuestionRow { n: u32, kind: String, kind_label: String /* "Opción múltiple" */, prompt: String, unit: String, origin: String /* "Autor", "IA, aprobada por the teacher (2026-12-22)" */, has_source: bool, citations: Vec<Citation { source, label: String, before: String, hit: String, after: String, note: Option<String> }>, answer: String }>`. A citation whose source cannot be read has all three parts empty and `note = Some(reason)`.
- Consumes: Task 2 source reading (read once per session and cached inside `Session`).

- [ ] **Step 1: Write failing tests:** in `report.rs` `should_locate_the_fragment_ignoring_case_spaces_and_bold`, `should_return_none_when_the_fragment_is_missing`; in `session.rs` `should_split_the_cited_passage_around_the_fragment`, `should_filter_questions_by_unit_kind_and_text`, `should_mark_questions_without_source` (kind `original`), `should_show_a_calculated_question_with_its_worked_example` (Atlantica: the prompt shows one dataset item, same rule as the report).
- [ ] **Step 2:** run. Expected: FAIL.
- [ ] **Step 3: Implement.** UI: left list (filters on top), right detail: prompt, expected answer, each citation as `Pág. 3 de convention-2026` with the passage and the hit in bold yellow; a red banner "Sin fuente" for questions without citations, so the missing-source count the spec promises is always visible.
- [ ] **Step 4:** `cargo test --workspace`, clippy; `report`/`bank` parity tests unchanged. Expected: PASS.
- [ ] **Step 5: Commit** `feat: Preguntas tab with the cited passage highlighted`.

### Task 4: Revisión tab (approve proposals)

**Files:** Modify `model.rs`, `ui.rs`; Test `tests/session.rs`.

**Interfaces:**
- Produces: `Session::proposals(&self) -> Vec<ProposalRow { file: PathBuf, id: String, prompt: String, model: String, input: String, status: String, problem: Option<String> /* why it cannot be approved now, from check_proposal */, citations: Vec<Citation> }>` reading `*.toml` in `<course folder>/proposals/` (none: empty list); `Session::approve(&mut self, file: &Path, approver: &str) -> Result<(), String>` (empty approver is `Escribe tu nombre para aprobar.`; otherwise `infrastructure::approve` with today's date, then re-open the session); `Session::reject(&mut self, file: &Path, approver: &str) -> Result<(), String>` writes `status = "rejected"` in the proposal file (same tolerant line edit as `approve`; atomic).
- Consumes: `load_proposal`, `check_proposal`, `approve`; the `today()` function moved from `examples/craft.rs` into `infrastructure` as `pub fn today() -> String` (the example uses it; test: `should_format_a_known_epoch_day`).

- [ ] **Step 1: Write failing tests:** `should_list_proposals_with_their_problem_when_a_check_fails`, `should_approve_a_proposal_and_add_the_question_to_the_course` (course re-read has the question, approver recorded), `should_refuse_an_empty_approver_name`, `should_refuse_a_proposal_whose_status_is_not_proposed_and_change_nothing` (byte-compare `course.toml`), `should_pick_up_edits_made_outside_before_approving` (change the proposal file after listing, then approve), `should_reject_a_proposal_and_leave_the_course_untouched`.
- [ ] **Step 2:** run. Expected: FAIL.
- [ ] **Step 3: Implement.** UI: list on the left, detail on the right (same passage view), a text box "Tu nombre" remembered for the session, buttons Aprobar / Rechazar; Aprobar is disabled while `problem` is `Some`, with the problem written under it.
- [ ] **Step 4:** `cargo test --workspace`, clippy. Expected: PASS.
- [ ] **Step 5: Commit** `feat: Revisión tab`.

### Task 5: Construir tab (validate, `.mbz`, report)

**Files:** Modify `model.rs`, `ui.rs`; Test `tests/session.rs`.

**Interfaces:**
- Produces: `Session::build(&mut self) -> Result<BuildOutcome { mbz: PathBuf, report: PathBuf, report_text: String, warnings: usize, questions_without_source: usize }, String>`: re-reads the course, runs `all_issues` with sources; any error -> `Err("El curso tiene N error(es); corrígelos antes de construir.")` and nothing is written; otherwise writes `build/course.mbz` and `build/report.md` atomically (create `build/` if needed; an existing build is replaced only after both new files are complete).
- Consumes: `write_mbz`/`mbz_bytes`, `audit_report`, `coverage`, `plan_course`.

- [ ] **Step 1: Write failing tests:** `should_write_the_mbz_and_the_report_when_the_course_is_sound`, `should_write_nothing_when_the_course_has_errors` (a build folder with an older `course.mbz` is left byte for byte), `should_replace_an_older_build`, `should_count_questions_without_source`, `should_fail_with_a_spanish_reason_when_the_folder_is_read_only` (skipped as root, like the approve rollback test), `should_produce_the_same_mbz_bytes_as_the_craft_command` (same course: `mbz_bytes`).
- [ ] **Step 2:** run. Expected: FAIL.
- [ ] **Step 3: Implement.** UI: big "Construir curso" button; result panel with the two file paths, "Abrir carpeta" (`open` crate or `xdg-open`/`explorer` via `std::process::Command`), the report text in a scroll area, and a one-line "Para cargarlo en Moodle: Administración del curso > Restaurar > sube `course.mbz`".
- [ ] **Step 4:** `cargo test --workspace`, clippy, `cargo test -p moodle-craft-infrastructure -- --ignored` (oracle still restores the Rust-built Atlantica). Expected: PASS.
- [ ] **Step 5: Commit** `feat: Construir tab`.

### Task 6: Packaging and CI release

**Files:** Create `.github/workflows/release.yml`, `docs/INSTALL.md` (English, for Valentín and the pilot; the Spanish one-pager for the professor is a section at its end), `crates/desktop/build.rs` only if an icon needs embedding (skip the icon if it takes more than a few lines); Modify `crates/desktop/src/main.rs` (`#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]`), `docs/RUST-STATUS.md`, `CLAUDE.md`.

**Interfaces:** Consumes the `moodle-craft` binary. Produces on a `v*` tag: `moodle-craft-linux-x86_64` (tar.gz) and `moodle-craft-windows-x86_64.zip` as release assets; release profile `lto = "thin"`, `strip = true`, `panic = "abort"` is **not** set (the worker thread relies on unwinding).

- [ ] **Step 1: Write the check first:** a CI job step on both OSes `cargo build --release -p moodle-craft-desktop` and a script `scripts/smoke_release.sh` that runs the release binary with `--version` and exits 0 (add `--version` handling in `main.rs` before any window is created, test `should_print_the_version_when_asked` in `tests/session.rs` through a `fn version_text() -> String`).
- [ ] **Step 2:** run the new test. Expected: FAIL, then PASS after the function exists.
- [ ] **Step 3: Implement** the workflow (matrix ubuntu/windows, `softprops/action-gh-release` or `gh release upload`, artifacts also uploaded on branches via `actions/upload-artifact` so Valentín can download a build from any PR), the `windows_subsystem` attribute and `docs/INSTALL.md`: where to download, "Windows may warn about an unsigned program: More info > Run anyway" (no signing in this plan), what to double-click, where `build/` appears.
- [ ] **Step 4:** push, download the Windows artifact from the CI run, check it is one `.exe` and report the size; on this Linux machine run the release binary against the mini course and a course in a folder with spaces. Expected: both CI jobs green, binary opens.
- [ ] **Step 5: Commit** `feat: release build and install notes`.

### Task 7: Retire the Python tool and the PHP builder (needs Valentín's go-ahead)

**Stop before this task and ask Valentín**: it removes the reference implementation. Do it only after he confirms he has run the window on a real course (Task 6 output) and the manual check of plan 3.

**Files:** Delete `moodle_craft/`, `tests/` (Python), `moodle/` (PHP builder), the `moodle-spec` JSON command and the Python-only docs sections; Modify `crates/infrastructure/tests/{cli,sources_parity}.rs` (drop the live-Python comparisons; keep the committed `tests/reference/python-*` fixtures as golden files), `CLAUDE.md`, `docs/WORKFLOW.md` (commands become the window / `craft`), `docs/PILOT.md`, `docs/RUST-STATUS.md`, `scripts/moodle_oracle.sh` if it calls the PHP builder.

- [ ] **Step 1: Write failing tests first:** none new; first make the tests that call `python3` read their expected output from committed golden files only (`should_print_the_same_validate_output_as_the_golden_files_when_run_on_mini_atlantica_and_a_broken_course`), run `cargo test --workspace` with `python3` removed from `PATH` (`env PATH=…`). Expected: PASS without Python.
- [ ] **Step 2:** `git rm` the Python, PHP and their docs; fix every reference (`grep -rn "python3\|moodle_craft/\|build_course.php" .`).
- [ ] **Step 3:** CI no longer needs Python; full verification: `cargo test --workspace`, clippy, `cargo test -p moodle-craft-infrastructure -- --ignored`.
- [ ] **Step 4: Commit** `chore: retire the Python reference and the PHP builder`.

---

## Open points for Valentín (settle while reading the plan)
1. **Scope of the first window:** read, review and build only; course and question forms in plan 5. The alternative (forms in this plan) roughly doubles it. My recommendation: ship this and try it with the teacher first.
2. **Windows warning:** no code signing here (a certificate costs money and needs an identity); the install notes tell her to click "Run anyway". Is that acceptable for the pilot?
3. **Task 7 timing:** I stop and ask before deleting Python and PHP.
