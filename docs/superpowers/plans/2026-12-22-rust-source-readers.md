# Rust source readers (PPTX, DOCX, PDF): implementation plan (plan 3)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `FileSources` reads `.pptx` (slides), `.docx` (headings) and `.pdf` (pages) as well as text, so every source the Python tool reads is read by Rust and the teacher can cite a PDF, a Word file or a presentation directly, with no conversion step.

**Architecture:** `crates/infrastructure/src/sources.rs` becomes a folder: `mod.rs` (`FileSources`, dispatch by extension), `text.rs` (today's code), `office.rs` (safe zip + XML helpers), `pptx.rs`, `docx.rs`, `pdf.rs`. The `SourceReader` port gains one defaulted method, `note`, so the report can warn that a PDF's text is extracted. Nothing else in `application` or `domain` changes except `place_label` learning `h3`.

**Tech Stack:** `zip` (deflate only), `roxmltree` (read-only XML), `pdf-extract` (pure Rust, per-page text). Exact versions pinned by `cargo add`; if a crate cannot be compiled on Windows CI or pulls a C library, replace it (see Task 3). No network at run time.

**Spec:** `docs/superpowers/specs/2026-12-22-rust-desktop-design.md` (6.5 Source reading). Reference behaviour for PPTX: `moodle_craft/sources.py` (`_slides`) and `tests/test_sources_formats.py`.

## Global Constraints

- All names in English; every message a teacher reads is Spanish and starts like the existing ones (`No se puede leer la fuente …`).
- A reader never panics and never hangs on a broken file: corrupt zip, wrong extension, encrypted or scanned PDF, an extractor panic (wrap it with `std::panic::catch_unwind`) all become `Err(SpecError)` with a reason, which V001 already shows after `Motivo:`.
- Zip safety: refuse archives with more than 10 000 entries and any single entry that inflates beyond 64 MiB (read with `Read::take`), with a Spanish error.
- Places: slide `s<N>` counting in show order; DOCX heading `h<N>`, the N-th heading in document order; PDF page `p<N>` counting every page (blank ones skipped but still counted, as for form-feed text). Text before the first DOCX heading is place `h0`, only if it is not blank.
- Labels: `s5` → `diapositiva 5`, `p3` → `pág. 3`, `h3` → `apartado 3`, anything else `art. N`.
- Dependencies point inward; `domain` and `application` get no new crate. Tests `should_x_when_y`; fixtures are built inside the tests (no binary files committed), by helpers in `crates/infrastructure/tests/common/office.rs`.
- Output of `validate`, `report` and `bank` for text sources stays byte-identical to today (parity tests keep passing). `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` stay green on ubuntu and windows CI; Python stays at 126 OK.

## Review Focus

- A zip that inflates to gigabytes, a truncated zip and a text file renamed `.pptx`: Spanish error, quickly, no memory blow-up. Pinned in Task 1.
- Word files made with Spanish Word, whose heading styles are named `Título 1` / `heading 1` and whose style ids differ: headings must still be found; empty headings still count in the numbering. Pinned in Task 2.
- PDF text with hyphenation at line ends, ligatures (`ﬁ`) and soft hyphens: a fragment typed by a person (`provisión`) must still be found. Pinned in Task 3.
- A scanned PDF (pages with no text) and an encrypted one: a clear Spanish reason, not "0 places" and not a crash. Pinned in Task 3.
- Text in PPTX tables and grouped shapes is read; notes, hidden-slide order tricks (file names not in show order) do not change the numbering. Pinned in Task 1.

---

### Task 1: `office.rs` helpers and the PPTX reader

**Files:**
- Modify: `crates/infrastructure/Cargo.toml` (add `zip`, `roxmltree`)
- Move: `crates/infrastructure/src/sources.rs` → `crates/infrastructure/src/sources/text.rs` (same code, `pub(super) fn places(text: &str) -> Vec<(String, String)>` plus the file read), and create `sources/mod.rs` holding `FileSources` with the existing unsupported-format check still in place
- Create: `sources/office.rs`, `sources/pptx.rs`
- Create: `crates/infrastructure/tests/common/office.rs` (test builders), `crates/infrastructure/tests/sources_pptx.rs`
- Test: existing `tests/sources.rs` must keep passing unchanged

**Interfaces:**
- Produces (`office.rs`): `pub(super) fn open(path: &Path, what: &str) -> Result<ZipArchive<File>, SpecError>` (`what` is `la presentación` / `el documento`; error `No se puede leer {what} {path}: {reason}`; rejects more than 10 000 entries) and `pub(super) fn entry(zip: &mut ZipArchive<File>, name: &str, what: &str, path: &Path) -> Result<String, SpecError>` (UTF-8 text of one entry, `take(64 MiB)`; over the limit is an error).
- Produces (`pptx.rs`): `pub(super) fn read(path: &Path) -> Result<Vec<(String, String)>, SpecError>` returning `("s1", text)…` in show order; text = the paragraphs (`a:p`, any depth: shapes, groups, tables) joined by `\n`, runs of a paragraph joined with no separator, trimmed; empty slides kept as `s<N>` with empty text.
- Produces (tests/common/office.rs): `make_pptx(slides_in_show_order: &[&str]) -> Vec<u8>` (file names deliberately not in show order, as in `tests/test_sources_formats.py::make_pptx`), `make_docx` and `make_pdf` come in Tasks 2 and 3.
- Consumes: `moodle_craft_application::SourceReader`, `SpecError`.

- [ ] **Step 1: Write failing tests** in `tests/sources_pptx.rs`: `should_read_slides_in_presentation_order_when_file_names_are_not_in_order` (slides `["uno","dos","tres"]` → keys `s1 s2 s3`, texts in that order), `should_join_runs_of_a_paragraph_without_space_and_paragraphs_with_newline`, `should_read_text_in_tables_and_grouped_shapes`, `should_not_read_notes`, `should_fail_with_spanish_message_when_the_file_is_not_a_pptx` (text renamed `.pptx`), `should_fail_when_the_zip_is_truncated`, `should_refuse_an_entry_that_inflates_beyond_the_limit` (a zip with a 70 MiB run of zeros compressed; asserts it errors and finishes in well under 5 s), `should_cite_a_pptx_slide_in_validate_and_report` (a course whose source is the built pptx: `validate` has no V001, the report quotes `diapositiva 2`). Make the dispatch in `mod.rs` call `pptx::read` for `.pptx`.
- [ ] **Step 2:** `cargo test -p moodle-craft-infrastructure --test sources_pptx`. Expected: FAIL (reader missing / still "todavía no soportado").
- [ ] **Step 3: Implement** `office.rs` and `pptx.rs` (follow `_slides`: `ppt/_rels/presentation.xml.rels` maps `r:id` → target, `ppt/presentation.xml` lists `p:sldId` in show order; target may start with `/ppt/` or be relative to `ppt/`). Parse with `roxmltree` (it refuses DTDs by default; keep it so).
- [ ] **Step 4:** Run `cargo test --workspace` and clippy. Expected: PASS, including the old text-source tests.
- [ ] **Step 5: Commit** `feat: read PPTX slides`.

### Task 2: DOCX reader

**Files:**
- Create: `crates/infrastructure/src/sources/docx.rs`; extend `tests/common/office.rs` with `make_docx`
- Modify: `sources/mod.rs` (dispatch `.docx`), `crates/application/src/feedback.rs` (`place_label` for `h<N>`)
- Test: `crates/infrastructure/tests/sources_docx.rs`, unit test in `feedback.rs`

**Interfaces:**
- Produces: `pub(super) fn read(path: &Path) -> Result<Vec<(String, String)>, SpecError>`: `("h1", "Heading text\nparagraph\nparagraph")…`. A paragraph (`w:p` in `word/document.xml`, including those inside tables) is a heading when its style (`w:pStyle`) is, in `word/styles.xml`, a style whose `w:name` lower-cased is `heading N` or `título N` (N = 1..9) or `Title`; its style id may be anything. The text of a paragraph is its `w:t` joined (`w:tab` as a space, `w:br` as `\n`). Paragraphs before the first heading form `h0` if not blank. Blank paragraphs are dropped.
- `make_docx(parts: &[(&str /*style name or ""*/, &str /*text*/)]) -> Vec<u8>` writes `styles.xml` with ids `Ttulo1`, `Estilo2`… to prove ids are not assumed.
- Consumes: `office::{open, entry}`.

- [ ] **Step 1: Write failing tests:** `should_group_paragraphs_under_their_heading`, `should_find_headings_when_style_ids_differ_from_names` (names `heading 1`, `Título 2`), `should_keep_numbering_when_a_heading_is_empty` (empty heading counts), `should_put_text_before_the_first_heading_in_h0`, `should_read_paragraphs_inside_tables`, `should_cite_h3_and_label_it_apartado_3` (course with a docx source: report says `Apartado 3 de <source>`), `should_label_h3_as_apartado_3` (unit, `place_label`), `should_fail_in_spanish_when_the_file_is_not_a_docx`.
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3: Implement** `docx.rs` and the `h` label; make the V008 message mention «…, una presentación .pptx o un documento .docx».
- [ ] **Step 4:** Run `cargo test --workspace`, clippy. Expected: PASS (the Python-parity tests still compare on text sources only).
- [ ] **Step 5: Commit** `feat: read DOCX headings`.

### Task 3: PDF reader, extraction notes and normalisation

**Files:**
- Modify: `crates/infrastructure/Cargo.toml` (add `pdf-extract`)
- Create: `crates/infrastructure/src/sources/pdf.rs`; extend `tests/common/office.rs` with `make_pdf`
- Modify: `crates/application/src/sources.rs` (`SourceReader::note`), `crates/application/src/report.rs` (print the note), `sources/mod.rs`
- Test: `crates/infrastructure/tests/sources_pdf.rs`, report test in `tests/report.rs`

**Interfaces:**
- Produces: `pub(super) fn read(path: &Path) -> Result<Vec<(String, String)>, SpecError>` → `("p1", text)…`, pages with no text skipped, numbering counts them; text cleaned by `clean_page(&str) -> String` (public inside the module for tests): a word broken by a hyphen at a line end (`-\n` followed by a lowercase letter) is joined, `\u{ad}` removed, ligatures `ﬀ ﬁ ﬂ ﬃ ﬄ` expanded, runs of spaces collapsed, lines kept.
- Produces (`application`): `trait SourceReader { fn read(..); fn note(&self, file: &str) -> Option<String> { None } }`; `FileSources::note` returns `Some("texto extraído de un PDF: puede tener errores de extracción; comprueba la cita en el original")` for `.pdf`. The report prints `  > Nota: <note>` under the quoted place of a source that has one.
- Errors (Spanish, shown after `Motivo:`): encrypted PDF (`está protegido con contraseña`), no extractable text in any page (`no tiene texto seleccionable: ¿es un escaneo?`), extractor failure or panic (`no se puede leer el PDF: <reason>`).
- `make_pdf(pages: &[&str]) -> Vec<u8>` builds a minimal valid PDF by hand (Helvetica, WinAnsiEncoding, one content stream per page, computed xref offsets); accents are written as their WinAnsi bytes.

- [ ] **Step 1: Write failing tests:** `should_read_one_place_per_page` (`p1 p2`), `should_count_blank_pages_when_numbering`, `should_join_a_word_hyphenated_at_a_line_end` (`pro-\nvisión` → `provisión`), `should_expand_ligatures_and_drop_soft_hyphens` (on `clean_page`), `should_find_a_typed_fragment_in_a_hyphenated_pdf_when_validating`, `should_fail_with_a_reason_when_the_pdf_has_no_text`, `should_fail_with_a_reason_when_the_file_is_not_a_pdf`, `should_not_panic_when_the_pdf_is_truncated` (cut the bytes in half; assert `Err`), `should_print_the_extraction_note_under_a_quoted_pdf_page`, `should_not_print_a_note_for_text_sources`.
- [ ] **Step 2:** Run. Expected: FAIL.
- [ ] **Step 3: Implement** with `pdf_extract::extract_text_by_pages`; call it inside `catch_unwind(AssertUnwindSafe(..))`. If `pdf-extract` fails to build on Windows CI or panics on the hand-made PDF, switch to `lopdf` page-by-page `extract_text` and keep the same interface; record the ruling in the ledger.
- [ ] **Step 4:** Run `cargo test --workspace` on Linux and push to check Windows CI (the crate must compile there). Expected: PASS.
- [ ] **Step 5: Commit** `feat: read PDF pages with an extraction note`.

### Task 4: Parity with Python, docs, manual check

**Files:**
- Create: `crates/infrastructure/tests/sources_parity.rs`
- Modify: `docs/SPEC-FORMAT.md` (sources section), `docs/RUST-STATUS.md`, `CLAUDE.md` status line, `docs/WORKFLOW.md` (drop the PPTX caveat), `docs/PILOT.md` if it mentions converting PDFs

**Interfaces:**
- Consumes: Tasks 1-3, `craft report`/`validate`, Python `python3 -m moodle_craft report`.

- [ ] **Step 1: Write failing tests:** `should_list_the_same_slides_as_python_when_reporting_a_pptx_course` (build a pptx with `make_pptx`, a course citing `s2`; run Python and `run(["report",…])`; compare the `Apartados sin preguntas` and `Cita` lines; skip with a note when `python3` is missing), `should_print_the_same_validate_output_as_python_for_a_pptx_course`. DOCX and PDF have no Python reader: their expected output is asserted directly (already in Tasks 2-3).
- [ ] **Step 2:** Run. Expected: FAIL only if a reader differs from Python; fix the reader, not the test.
- [ ] **Step 3: Docs:** `SPEC-FORMAT.md` lists the four source kinds with their places (`12`, `p3`, `s5`, `h3`) and says a PDF is read directly and flagged in the report; remove "convert it once, outside this tool" and "Word files are not read yet".
- [ ] **Step 4:** Full verification: `cargo test --workspace`, clippy, `python3 -m unittest discover -s tests` (126 OK), `cargo test -p moodle-craft-infrastructure -- --ignored`. Add to `docs/RUST-STATUS.md` a **manual check for Valentín**: run `craft validate` and `craft report` on three real files of the professor (one PDF, one Word, one presentation) and look at the quoted passages; write down what extraction gets wrong.
- [ ] **Step 5: Commit** `feat: source readers parity and docs`.
