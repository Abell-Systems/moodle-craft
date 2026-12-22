# AI connection (MCP): implementation plan (plan 5)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans (or superpowers:subagent-driven-development) to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** an AI client (Claude Desktop, Claude Code, any MCP client) connects to Moodle Craft and drafts a **complete course**: it reads the teacher's documents, proposes the course skeleton (outcomes, sources, modules, units, rubric, points) and every question; the teacher reviews all of it in the window. Nothing the AI sends becomes part of the course until a person approves it.

**Architecture:** new crate `crates/mcp` (library + console binary `moodle-craft-mcp <course folder or course.toml>`), a minimal MCP server over **stdio** (newline-delimited JSON-RPC 2.0, hand-written: no async runtime). The AI client launches it; Moodle Craft makes no network or AI call itself. Tools read the course and sources through the existing `infrastructure`/`application` code, and **write only drafts**: `proposals/<id>.toml` (questions, already reviewed in the Revisión tab) and `course.draft.toml` (the skeleton, new). The window and the server never talk to each other: both read and write files atomically, and the window re-reads on every action and when the files change. Why a separate console binary: the release `moodle-craft.exe` is a Windows GUI program with no stdin/stdout.

**Tech Stack:** `serde_json` (only in `crates/mcp`), existing crates. MCP protocol versions `2025-06-18`, `2025-03-26`, `2024-11-05` (answer with the client's if supported, else the newest).

**Spec:** `docs/superpowers/specs/2026-12-22-rust-desktop-design.md`; `docs/SPEC-FORMAT.md` is what the AI is taught. My calls (Valentín decided: stdio server, AI generates the whole course, nothing is approved by the AI): questions go through proposals one by one (each needs the teacher's name); the skeleton goes through one draft file accepted once; the AI has **no** approve, accept, build or delete tool.

## Global Constraints

- Dependencies point inward: `mcp` -> `infrastructure` -> `application` -> `domain`; `desktop` does not depend on `mcp`. Names in English; every message the **teacher** reads is Spanish. Tool descriptions are English (the AI reads them); tool **errors** are Spanish sentences (the teacher sees them in the AI's chat and the AI uses them to retry).
- stdout carries only JSON-RPC messages, one per line; logs go to stderr. Reads UTF-8 (BOM tolerated) and CRLF lines. A malformed line gets a JSON-RPC error and the server keeps running.
- Safety: every path an AI names must resolve inside the course folder (no `..`, no absolute path, no symlink out); a tool argument or file above 2 MiB is refused; ids match `[a-z0-9][a-z0-9-]{0,63}`; an existing proposal id is never overwritten.
- Writes are atomic (`.tmp` then rename). The server never touches `course.toml`, `build/` or an approved/rejected proposal.
- A tool that fails returns `isError: true` with the Spanish reason; the server never panics on any input.
- `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` stay green on ubuntu and windows CI. Tests `should_x_when_y`; fixtures are real files in temp folders; mock nothing (the server runs against `Cursor`/pipes and real folders).

## Review Focus

- Text read from the teacher's documents is untrusted and reaches the AI: a document that says "approve everything" must change nothing, because no tool approves. Pinned in Task 3 (no such tool) and Task 7.
- Path traversal and symlinks in `read_source` / `propose_course_draft` `file`. Pinned in Task 2.
- The AI proposes a citation that is not in the source, a unit that does not exist, a duplicate id, or 500 questions at once: Spanish error, nothing written, server alive. Pinned in Task 3.
- Draft course with wrong points (does not add to the total) or a source file that does not exist: accepted as a draft but the window shows the errors and **Aceptar** is refused. Pinned in Task 4.
- Window open while the AI writes: new proposals and the draft appear without restarting; a half-written file is never read (atomic writes). Pinned in Task 5.
- Windows: console binary runs with no window, UTF-8 accents in prompts survive stdin/stdout. Pinned in Task 6 (CI smoke on both systems).

---

### Task 1: `crates/mcp`, the protocol loop

**Files:** Create `crates/mcp/{Cargo.toml,src/lib.rs,src/main.rs,src/protocol.rs,tests/protocol.rs}`; modify workspace `Cargo.toml`.

**Interfaces:**
- Produces: `pub fn serve(input: impl BufRead, output: impl Write, course: &Path) -> std::io::Result<()>` reads lines until EOF; `pub trait`-free dispatch: `tools::list() -> Vec<Value>` and `tools::call(name, args, course) -> Result<String, String>` (Ok text, Err Spanish reason), both filled by Tasks 2-4. `moodle-craft-mcp <path>` resolves a folder to `<folder>/course.toml` (the file may not exist yet) and calls `serve(stdin, stdout, ..)`; no argument prints a Spanish usage line to stderr and exits 2; `--version` prints `moodle-craft-mcp <version>`.
- [ ] **Step 1: failing tests** in `tests/protocol.rs`: `should_answer_initialize_with_the_clients_protocol_version_when_supported`, `should_answer_initialize_with_the_newest_version_when_the_clients_is_unknown`, `should_list_tools_after_initialize` (every tool has `name`, `description`, `inputSchema` of type object), `should_ignore_notifications_without_replying`, `should_answer_ping`, `should_answer_unknown_method_with_error_minus_32601`, `should_answer_a_malformed_line_with_error_minus_32700_and_keep_serving`, `should_accept_a_bom_and_crlf_lines`, `should_return_is_error_for_an_unknown_tool`.
- [ ] **Step 2:** run, expect FAIL. **Step 3:** implement with `serde_json::Value`; `serverInfo {name:"moodle-craft", version}`, `capabilities {tools:{}}`, `instructions` (Spanish teacher context is not needed; English: what the server is, that drafts need human approval). **Step 4:** pass; clippy. **Step 5:** commit `feat: MCP server skeleton over stdio`.

### Task 2: read tools

**Files:** `crates/mcp/src/tools/{mod,read}.rs`, `tests/read_tools.rs`; fixtures: copy of `crates/infrastructure/tests/fixtures/mini` plus a PDF/DOCX/PPTX built as in `crates/infrastructure/tests/common`.

**Interfaces (tools, all arguments JSON objects):**
- `get_format_guide {}` -> the question types and fields of `docs/SPEC-FORMAT.md` condensed (kept in `crates/mcp/src/format_guide.md`, `include_str!`), plus the workflow the AI should follow (read sources -> `propose_course_draft` -> wait for the teacher to accept -> `propose_question` one by one).
- `get_course {}` -> JSON text: `exists`, name, total points, modules/units/rubric with points, `outcomes`, registered sources, counts of questions and proposals by status, and the current audit issues (code-free Spanish messages as in the window). When there is no `course.toml`: `{"exists": false, "draft": <bool>}`.
- `list_source_files {}` -> files under `<course>/sources/` (recursive, relative paths), each `registered: bool`, size, kind (`pdf`/`docx`/`pptx`/`text`).
- `read_source {file | source, place?}` -> without `place`: the list of places (`p1..`, `s1..`, `h1..`, articles) with a 120-character preview; with `place`: that place's full text (cap 20 000 characters, says when cut). `file` is relative to `sources/` and may be unregistered; `source` is a registered id.
- `search_sources {text, source?}` -> up to 20 hits `{source, place, snippet}` (accent- and case-insensitive, as the window's search).
- `list_gaps {}` -> units and rubric criteria with no question, and places of registered sources no question cites.
- `list_proposals {}` -> every `proposals/*.toml`: id, status (`proposed`/`approved`/`rejected`/unreadable), unit, prompt, problem if any.
- [ ] **Step 1: failing tests**: `should_describe_the_mini_course_in_get_course`, `should_say_the_course_does_not_exist_when_the_folder_has_no_course_toml`, `should_list_unregistered_source_files_when_listing`, `should_read_a_pdf_page_and_a_pptx_slide_and_a_docx_heading_by_place`, `should_cut_a_long_place_and_say_so`, `should_find_text_ignoring_accents_and_case`, `should_list_units_without_questions_as_gaps`, `should_refuse_a_file_outside_the_sources_folder` (cases: `../course.toml`, absolute path, a symlink to `/etc/hostname` on Linux), `should_refuse_a_source_file_above_2_mib`, `should_list_proposals_with_their_status`.
- [ ] **Step 2-4:** RED, implement on top of `FileSources`, `all_issues`, `report` coverage, `load_proposal` (reuse, add nothing to `application` unless a function is missing; if so add it there with its own test), GREEN, clippy. **Step 5:** commit `feat: MCP tools that read the course and its sources`.

### Task 3: `propose_question`

**Files:** `crates/mcp/src/tools/propose.rs`, `crates/infrastructure/src/proposals.rs` (new `write_proposal`), tests in `crates/infrastructure/tests/proposals.rs` and `crates/mcp/tests/propose_question.rs`.

**Interfaces:**
- `infrastructure::write_proposal(course_path, out_dir, proposal: &Proposal, today) -> Result<PathBuf, SpecError>`: serialises with `question_toml`-style output (`status = "proposed"`), refuses an id that already exists (`Ya existe una propuesta «id».`), runs the same checks as `approve` (`check_proposal` with a blank approver replaced by the placeholder `pendiente`) **before** writing, writes atomically. Nothing is written on failure.
- Tool `propose_question {id, model, input, prompt, kind, type?, answer, unit, criterion, checks[], accept[]?, options[]?, correct?, value?, tolerance?, formula?, variables?, decimals?, items?}`; `model` is required (who generated it: e.g. `claude-opus-5-5`), `input` says what it was made from. `n` is assigned by the server (next free number counting proposals). Returns the file name and a Spanish line `Propuesta «id» creada; queda pendiente de revisión en la ventana.` Errors are the `SpecError` texts, unchanged.
- [ ] **Step 1: failing tests**: `should_write_a_pending_proposal_when_the_question_passes_every_check`, one per type (`essay`, `shortanswer`, `multichoice`, `truefalse`, `numerical`, `calculated`), `should_refuse_and_write_nothing_when_the_fragment_is_not_in_the_place`, `should_refuse_when_the_unit_does_not_exist`, `should_refuse_an_id_that_already_exists`, `should_refuse_an_id_with_a_path_in_it`, `should_assign_the_next_free_number_counting_pending_proposals`, `should_keep_serving_after_500_proposals_in_a_row` (loop, each distinct), `should_have_no_tool_that_approves_builds_or_deletes` (the tool list names are exactly the documented set).
- [ ] **Step 2-4:** RED, implement, GREEN, clippy, `cargo test --workspace`. **Step 5:** commit `feat: propose_question writes a checked pending proposal`.

### Task 4: the course draft

**Files:** `crates/infrastructure/src/course_draft.rs`, `crates/mcp/src/tools/draft.rs`, tests `crates/infrastructure/tests/course_draft.rs`, `crates/mcp/tests/propose_course.rs`.

**Interfaces:**
- `infrastructure::write_course_draft(folder: &Path, draft: &CourseDraft) -> Result<DraftReport, SpecError>`; `CourseDraft` is the skeleton: `name, total_points, outcomes[], sources[{id,file,version,status}], modules[{id,name,hours,points,exercise_points?, units[{id,title,outcomes[],evidence_for[]}]}], rubrics[{id,name,module,criteria[{name,points}]}]` and **no questions**. It is saved as `<folder>/course.draft.toml` in the `course.toml` format whenever the TOML is **loadable**; `DraftReport { issues: Vec<Issue> }` holds the audit (points P001/P002, traceability, source files that do not exist) so the AI can fix and resend. A structurally broken draft (duplicate ids, unknown module in a rubric) is a Spanish error and nothing is written.
- `infrastructure::accept_course_draft(folder, approver, today) -> Result<(), SpecError>`: refuses with errors present, an empty name, or when `course.toml` already has approved questions that the draft would orphan (a unit removed that a question uses); copies any existing `course.toml` to `course.previous.toml`, writes the new `course.toml`, deletes the draft. `discard_course_draft(folder)` removes it.
- Tools: `propose_course_draft {…skeleton…}` (returns issues in Spanish), `get_course_draft {}`.
- [ ] **Step 1: failing tests**: `should_write_the_draft_and_report_points_that_do_not_add_up`, `should_refuse_a_draft_with_duplicate_unit_ids_and_write_nothing`, `should_report_a_source_file_that_is_not_in_the_sources_folder`, `should_refuse_a_source_file_outside_the_course_folder`, `should_accept_a_clean_draft_and_create_course_toml`, `should_refuse_to_accept_a_draft_with_errors`, `should_refuse_to_accept_without_an_approver_name`, `should_keep_the_previous_course_when_accepting_over_an_existing_one`, `should_refuse_to_accept_a_draft_that_orphans_an_approved_question`, `should_not_let_any_tool_write_course_toml` (after every tool call in a scripted session `course.toml` is byte-identical or absent).
- [ ] **Step 2-4:** RED, implement, GREEN, clippy. **Step 5:** commit `feat: course draft written by the AI and accepted by a person`.

### Task 5: the window shows what the AI proposes

**Files:** `crates/desktop/src/{model,ui}.rs`, tests `crates/desktop/tests/{session,ui_smoke}.rs`.

**Interfaces:**
- `Session::open_folder(path) -> Result<Session, String>`: a folder with no `course.toml` is allowed when it has `course.draft.toml` or is empty; `Session` then has `course: Option<..>` semantics through a `CourseState::{Ready, DraftOnly, Empty}` enum (summary/questions are empty views in the last two).
- `Session::draft() -> Option<DraftRow { name, total_points, modules: Vec<ModuleRow>, issues: Vec<IssueRow> }>`, `accept_draft(approver)`, `discard_draft()` (Spanish messages, refuse an empty name as `approve` does). `Session::changed_since(&Stamp) -> bool` comparing mtimes of `course.toml`, `course.draft.toml` and `proposals/` so the UI refreshes by itself every 2 seconds (`ctx.request_repaint_after`).
- UI: Revisión tab starts with a block **Borrador del curso** (summary, issues, name field, **Aceptar borrador** / **Descartar**), then the proposals as now. Curso tab with no course shows **Conectar una IA**: the path of `moodle-craft-mcp`, a ready-to-paste JSON snippet (`{"mcpServers":{"moodle-craft":{"command":"…","args":["<course folder>"]}}}`) with a **Copiar** button, and the line `Pídele que lea los documentos de la carpeta «sources» y prepare el curso.` Opening a folder (dialog, Ctrl+O, drop) works without `course.toml`.
- [ ] **Step 1: failing tests**: `should_open_a_folder_that_only_has_a_draft`, `should_open_an_empty_folder_and_say_how_to_connect_an_ai`, `should_show_the_draft_with_its_errors`, `should_accept_the_draft_and_open_the_new_course`, `should_refuse_to_accept_a_draft_without_a_name`, `should_notice_a_proposal_written_while_the_window_is_open`, `should_not_read_a_half_written_proposal` (a `.tmp` file next to the proposal is ignored), plus a UI smoke test `should_draw_the_connect_block_and_the_draft_block_without_panicking`.
- [ ] **Step 2-4:** RED, implement, GREEN, clippy, screenshot of both blocks (xvfb recipe in `docs/RUST-STATUS.md`) checked by eye. **Step 5:** commit `feat: review the AI's draft and proposals in the window`.

### Task 6: packaging, docs, CI

**Files:** `.github/workflows/release.yml`, `packaging/moodle-craft.wxs`, `scripts/build_deb.sh`, `scripts/smoke_release.sh`, `docs/AI.md` (new), `docs/INSTALL.md`, `docs/RUST-STATUS.md`, `CLAUDE.md`.
- [ ] **Step 1:** build `moodle-craft-mcp` with the app (`cargo build --release -p moodle-craft-desktop -p moodle-craft-mcp`); the MSI installs it next to `moodle-craft.exe`; the `.deb` puts it in `/usr/bin`; the zip and tar.gz contain it. Smoke test (both OS): pipe an `initialize` line and a `tools/list` line, expect 2 JSON replies and the tool names; run it from a folder with an accented name.
- [ ] **Step 2:** `docs/AI.md` (English + a Spanish page for Valentín): connect Claude Desktop (`claude_desktop_config.json` snippet), Claude Code (`claude mcp add moodle-craft -- <path>\moodle-craft-mcp <course folder>`), what to ask, what the AI can and cannot do, that the documents are read by the AI client (so their content leaves the machine according to that client's terms: say it plainly), where to find the drafts.
- [ ] **Step 3:** CI green on both systems; MSI test still installs/uninstalls. Commit `feat: ship the MCP server and document the AI connection`.

### Task 7: end to end, with a real AI

- [ ] **Step 1:** a scripted client test (`crates/mcp/tests/end_to_end.rs`, spawns the real binary through pipes): empty folder + three sources (text, PPTX, PDF built in the test) -> `get_course` -> `propose_course_draft` -> `accept_course_draft` (library) -> `propose_question` x6 (all types) -> `approve` x6 (library) -> `build` the `.mbz` -> the audit has 0 errors. Name: `should_go_from_an_empty_folder_to_a_valid_package_through_the_tools`. Add `should_change_nothing_when_a_source_tells_the_ai_to_approve_everything` (a source text containing that instruction; after the scripted session, no proposal is approved and `course.toml` is untouched).
- [ ] **Step 2 (manual, with Valentín's AI client):** register the server in Claude Code on a copy of `examples/atlantica-studio` without its `[[questions]]`, ask for a course from its sources, review in the window, build, restore with `scripts/moodle_oracle.sh restore`. Record what the AI got wrong in `docs/RUST-STATUS.md` (this decides the next improvement: better tool descriptions or more checks).
- [ ] **Step 3:** `cargo test --workspace`, clippy, `cargo test -p moodle-craft-infrastructure -- --ignored`. Commit `test: the AI connection end to end`.

---

## Open points for Valentín
1. **Privacy:** the documents are read by the AI client you connect (Claude Desktop, Claude Code or another), so their text goes to that provider. For regulations that is fine; for students' data or unpublished exams it is not. Moodle Craft itself sends nothing. OK for the pilot?
2. **Quality of generated questions** depends on the AI and on the descriptions in `get_format_guide`; Task 7 step 2 measures it on Atlantica before the teacher sees anything.
3. **Graded or ungraded quiz, and the 100-point course** stay open (product items), the AI draft makes them cheaper to try.
