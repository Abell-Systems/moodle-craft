# Materials in the course (piece 1a) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans (or subagent-driven-development) to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax.

**Goal:** A document the teacher marks "Se muestra a los alumnos" is packed into the `.mbz` as a Moodle File resource in its unit's section.

**Architecture:** The flag lives in a sidecar `student-visible.txt` in the course folder (works before `course.toml` exists, no TOML rewriting). `Source` gets `student_visible` and `unit`; `plan_course` lists visible sources per section; `mbz_bytes` reads the files from the course folder and writes `files.xml`, `files/<sha1[0..2]>/<sha1>` and one `resource` activity each. The documents list in the guide gets the checkbox.

**Tech Stack:** Rust 2024 workspace, `sha1`/`sha2` (check what `infrastructure` already depends on before adding one), egui 0.38. Moodle 5.1 verified in the local Docker with `scripts/moodle_oracle.sh`.

**Spec:** `docs/superpowers/specs/2026-12-23-materials-and-exams-design.md`, piece 1. **Out of this plan (piece 1b, own plan):** reading `.xlsx` as a source, video links and transcripts, the unit table in the UI.

## Global Constraints

- Default is hidden: a document enters the course only if listed in `student-visible.txt`.
- Teacher-facing text in Spanish; code, tests, docs, commits in English; no personal or institution names in tracked files.
- No network or AI calls. `domain` has no I/O; `application` has no I/O (it carries file names, not bytes).
- Tests `should_x_when_y`, real files, no mocks between layers. Same plan and same files give the same bytes (reproducible `.mbz`).
- A visible file over 50 MB (`MAX_MATERIAL_BYTES = 50 * 1024 * 1024`) is not packed and the audit warns in Spanish.
- Run `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` before each commit.

## Review Focus

- A visible source whose file is missing on disk: error naming the file, not a panic.
- Two visible sources with the same file name (different folders): both packed, distinct entries.
- File names with accents, spaces, or `&`/`<` (XML escaping; Moodle stores the name as is).
- `student-visible.txt` listing a name that is not in `sources/` (ignored, no failure); CRLF line endings; blank lines.
- A visible source whose `unit` is in no module: goes to the general section and the audit warns.
- A course with no visible sources: the `.mbz` is byte-identical to today's (golden files still pass).

---

### Task 1: Domain and loader

**Files:** Modify `crates/domain/src/course.rs`, `crates/infrastructure/src/course_toml.rs`; Test `crates/infrastructure/tests/course_toml.rs`.

**Interfaces:**
- Produces: `Source { …, student_visible: bool, unit: Option<String> }`; `pub fn visible_files(course_folder: &Path) -> Vec<String>` and `pub fn set_visible(course_folder: &Path, file: &str, visible: bool)` in `crates/infrastructure/src/student_visible.rs`, re-exported from `lib.rs`. `file` is the path as in `course.toml` (`sources/policy.md`).
- Consumes: `parse_course(source, base)` already receives `base`.

- [ ] **Step 1: Tests (RED)** in `crates/infrastructure/tests/course_toml.rs`: `should_hide_every_source_when_there_is_no_visibility_file`; `should_show_only_the_sources_listed_in_student_visible_txt` (also with CRLF and a blank line); `should_read_the_optional_unit_of_a_source`; `should_ignore_names_in_student_visible_txt_that_match_no_source`. New file `crates/infrastructure/tests/student_visible.rs`: `should_add_and_remove_a_file_when_toggling_visibility` and `should_not_duplicate_a_file_when_set_visible_twice`. Fix every `Source { … }` literal in existing tests with `student_visible: false, unit: None`.
- [ ] **Step 2:** Run `cargo test -p moodle-craft-infrastructure`. Expected: compile failure (new fields/functions missing).
- [ ] **Step 3:** Add the two fields to `Source`. `parse_source(raw, visible: &[String])` sets `student_visible = visible.contains(&file)` and `unit` from an optional `unit` key. `parse_course` reads `visible_files(base)`.
- [ ] **Step 4:** Implement `student_visible.rs`: one file name per line, trimmed, blanks skipped; `set_visible` rewrites the file sorted and deduplicated, creating the folder if needed, best effort (never panics).
- [ ] **Step 5:** `cargo test --workspace` green; commit `feat: sources can be shown to students (sidecar file)`.

### Task 2: Plan and audit

**Files:** Modify `crates/application/src/course_plan.rs`, `crates/application/src/validate.rs`; Test `crates/application/tests/course_plan.rs` (follow the existing file), `crates/application/tests/validate.rs`.

**Interfaces:**
- Produces: `pub struct MaterialPlan { pub title: String, pub file: String }`; `SectionPlan.materials: Vec<MaterialPlan>`; `CoursePlan.general_materials: Vec<MaterialPlan>`. `title` is the file name without folder (`policy.md`). Audit issues: warning `MATERIAL_UNIT_UNKNOWN` (reference `source:<id>`): «El documento «X» se muestra a los alumnos pero su unidad «U» no existe; irá a la sección general.»
- Consumes: `Source.student_visible`, `Source.unit` from Task 1.

- [ ] **Step 1: Tests (RED):** `should_put_a_visible_source_in_the_section_of_its_unit`; `should_put_a_visible_source_without_unit_in_the_general_materials`; `should_leave_hidden_sources_out_of_the_plan`; `should_warn_when_the_unit_of_a_visible_source_is_in_no_module` (and send it to the general materials).
- [ ] **Step 2:** Run `cargo test -p moodle-craft-application`; expected FAIL (no such fields).
- [ ] **Step 3:** Implement in `section()` and `plan_course`; add the check to `all_issues`. Update the struct literals in tests.
- [ ] **Step 4:** `cargo test --workspace` green; commit `feat: plan lists the materials of each section`.

### Task 3: The `.mbz` carries the files

**Files:** Create `crates/infrastructure/src/mbz/activity/resource.rs`, `crates/infrastructure/src/mbz/files.rs`; Modify `mbz/mod.rs`, `mbz/package.rs` (accept bytes: `add_bytes`), `activity/mod.rs`, `cli.rs`, `crates/desktop/src/model.rs`; Test `crates/infrastructure/tests/mbz_materials.rs`; modify `scripts/moodle_oracle.sh` (dump lists `resource` rows).

**Interfaces:**
- Changes: `mbz_bytes(plan: &CoursePlan, base: &Path) -> Result<Vec<u8>, MbzError>` and `write_mbz(plan, base, out)`; `base` is the folder of `course.toml`. Update all callers (`cli.rs`, `model.rs`, tests, `crates/infrastructure/examples` if any).
- Produces: per visible file one activity `resource` (cmid, instance, context like the others via `place("resource", title, section, ids)`), `files.xml` with the file records, `files/<sha1[0..2]>/<sha1>` entries, and `inforef.xml` of the activity pointing at the file id. `MbzError` for a missing file: «No se encuentra el documento «X» que debía ir en el curso.»
- Size rule: a file over `MAX_MATERIAL_BYTES` is skipped (not an error); the audit warning `MATERIAL_TOO_BIG` is added in `validate` using file metadata through the existing `Sources` port or `base` (decide which keeps `application` free of I/O; record the ruling).

- [ ] **Step 1: Reference.** In the local Moodle (`~/moodle-local`), create a course with one File resource, back it up (`php admin/cli/backup.php --courseid=N --destination=…`), unpack, and copy the `resource.xml`, `inforef.xml`, and `files.xml` structure into `crates/infrastructure/tests/reference/resource/` as golden samples. Never print credentials.
- [ ] **Step 2: Tests (RED)** in `mbz_materials.rs` (unpack the produced `.mbz` with `tar`/`flate2` as `mbz_skeleton.rs` does): `should_write_a_resource_activity_in_the_section_of_the_unit`; `should_store_the_file_under_its_sha1_in_files`; `should_list_the_file_in_files_xml_with_name_size_and_mimetype`; `should_point_the_activity_inforef_at_the_file`; `should_fail_naming_the_file_when_a_visible_document_is_missing`; `should_skip_a_file_over_the_size_limit`; `should_produce_identical_bytes_twice`; `should_keep_the_old_package_unchanged_when_no_source_is_visible` (compare with the existing golden bytes/rows).
- [ ] **Step 3:** Run `cargo test -p moodle-craft-infrastructure --test mbz_materials`; expected FAIL.
- [ ] **Step 4:** Implement `resource.rs` (`resource.xml` + `module.xml` through `write_common`, pattern of `page.rs`) and `files.rs` (sha1 of the content, mimetype from the extension: pdf, docx, pptx, xlsx, md, txt, fallback `application/octet-stream`; ids from `Ids`). `files.xml` replaces the static empty one only when there are files. Add the `"resource"` arm in the activity match and the section lists.
- [ ] **Step 5:** Restore the produced `.mbz` with `scripts/moodle_oracle.sh restore` on the example course with two visible documents; extend `dump` with `SELECT 'resource', name FROM mdl_resource …` and the file rows (`mdl_files`, component `mod_resource`); read the output and check in the Moodle web UI (http://localhost:8080) that the file downloads. Delete the test course afterwards with `delete`.
- [ ] **Step 6:** `cargo test --workspace` + clippy green; commit `feat: visible documents travel in the .mbz as File resources`.

### Task 4: The checkbox in the documents step

**Files:** Modify `crates/desktop/src/ui/guide_view.rs`, `crates/desktop/src/ui.rs`, `crates/desktop/src/guide.rs` (helper `is_visible(folder, file)` if useful); Test `crates/desktop/tests/guide_ui.rs`.

**Interfaces:**
- Consumes: `visible_files`, `set_visible` (Task 1). Produces: `App::toggle_visible(&mut self, file_name: &str)` and the row text «Se muestra a los alumnos» next to each document in «Documentos añadidos (N)».

- [ ] **Step 1: Tests (RED):** `should_show_a_checkbox_for_each_added_document_unchecked_by_default`; `should_mark_a_document_for_students_when_toggled_and_remember_it`; `should_forget_the_mark_when_the_document_is_removed`; `should_tell_how_many_documents_go_to_the_students_on_the_build_step` («N documentos para los alumnos»).
- [ ] **Step 2:** Run `cargo test -p moodle-craft-desktop --test guide_ui`; expected FAIL.
- [ ] **Step 3:** Implement. `remove_document` also calls `set_visible(.., false)`. Add a line under the list: «Marca solo lo que quieres que vean tus alumnos. Los demás documentos solo sirven para comprobar las preguntas.»
- [ ] **Step 4:** Take a Linux screenshot of the documents step (xvfb, as in earlier releases) and look at it; do not commit the example.
- [ ] **Step 5:** `cargo test --workspace` + clippy green; commit `feat(ux): choose which documents the students see`.

### Task 5: Skill, docs, release

**Files:** Modify `skills/moodle-craft-course/SKILL.md`, `crates/mcp/src/tools/draft.rs` and `format_guide.md` (so the draft accepts `unit` in a source; check how the draft writer treats unknown keys first and add a test in `crates/mcp/tests/propose_course.rs`: `should_keep_the_unit_of_a_source_in_the_draft`), `docs/AI.md`, `docs/UX-REVIEW.md`; bump version.

- [ ] **Step 1:** Skill: tell Claude to set `unit` on the sources that look like course materials (slides, readings) and never to decide visibility ("she chooses in the window").
- [ ] **Step 2:** Test above RED → implement → GREEN.
- [ ] **Step 3:** Bump the workspace version (next minor), `cargo update -w --offline`, full tests and clippy.
- [ ] **Step 4:** Branch, PR, wait for the 6 checks, and ask Valentín before merging and tagging (a "y" to the release question covers it).
