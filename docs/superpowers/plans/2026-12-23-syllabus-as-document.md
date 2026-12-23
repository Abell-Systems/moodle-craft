# The syllabus as a document: implementation plan

> Piece 2 of `docs/superpowers/specs/2026-12-23-materials-and-exams-design.md`. Executed inline.

**Goal:** the teacher marks one document as the official syllabus; Claude reads it first and takes modules, units and outcomes from it.

**Architecture:** no new reader. The syllabus is a PDF/DOCX the existing readers already handle. A sidecar `syllabus.txt` in the course folder holds the one marked file (as `student-visible.txt` does). The MCP `list_source_files` flags it, the window has one checkbox per document, and the skill tells Claude what to do with it. Points and hours are never invented: Claude asks the teacher in plain words unless the syllabus states them.

**Spec constraint:** the real shape of the syllabus is only known from the public template (competencies, learning outcomes R1.., activities with hours, assessment system, contents, bibliography). The wording in the skill names those sections; tune it against a real file when the teacher supplies one.

## Task 1: `syllabus.txt` (infrastructure)
- `crates/infrastructure/src/syllabus.rs`: `pub fn syllabus_file(course_folder: &Path) -> Option<String>`, `pub fn set_syllabus(course_folder: &Path, file: Option<&str>)` (best effort, one file only; setting another replaces it).
- Tests in `crates/infrastructure/tests/syllabus.rs`: `should_remember_the_syllabus_when_set`, `should_replace_the_syllabus_when_another_is_set`, `should_forget_the_syllabus_when_cleared`, `should_return_none_when_nothing_is_set`.

## Task 2: MCP flags it
- `list_source_files` rows gain `"syllabus": bool`.
- Test in `crates/mcp/tests/read_tools.rs`: `should_flag_the_syllabus_when_listing_sources`.

## Task 3: window
- `App::is_syllabus(&str) -> bool`, `App::toggle_syllabus(&str)` in `ui.rs`; checkbox «Es la guía docente de la asignatura» next to each document in both lists (`guide_view.rs`); marking one unmarks the previous.
- Tests in `crates/desktop/tests/guide_ui.rs`: `should_mark_one_document_as_the_syllabus_when_checked`, `should_show_the_syllabus_checkbox_when_documents_exist`.

## Task 4: skill and docs
- `skills/moodle-craft-course/SKILL.md` and `crates/mcp/src/format_guide.md`: read the `syllabus: true` file first; modules ← its thematic blocks, units ← its contents, outcomes ← its learning outcomes (R1…); ask points and hours in plain words unless it states them; never invent them.
- `docs/AI.md`, `docs/UX-REVIEW.md` status line.
- Test: `should_tell_claude_to_read_the_syllabus_first` on the format guide text.
