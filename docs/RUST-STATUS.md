# Rust foundation: status

Plan 1 (`docs/superpowers/plans/2026-12-22-rust-foundation-and-mbz.md`) is done and merged. Plan 2 (`docs/superpowers/plans/2026-12-22-rust-audit-and-bank.md`) is done and merged. Plan 3 (`docs/superpowers/plans/2026-12-22-rust-source-readers.md`) is done and merged. Plan 4 (`docs/superpowers/plans/2026-12-22-rust-desktop-window.md`) is done and merged; task 7 retired Python and PHP (branch `retire-python`). Valentín's final validation on Windows is pending.

## What works
- `course.toml` is read into a domain model (`crates/domain`) with the same checks and Spanish messages as the Python tool, including the calculated-question formulas and datasets.
- The course plan (sections, pages, rubrics, exercises, quizzes) comes from the model (`crates/application`).
- `crates/infrastructure` writes a Moodle 5.1 `.mbz` from a course plan: general section with the announcements forum and the question bank, one section per module with a page per unit, the six question types (essay, short answer, multiple choice, true/false, numerical, calculated), one ungraded practice quiz per module, one assignment with a rubric per graded item, and the gradebook.
- The same course always gives the same bytes.
- **Parity check:** the Atlantica example, built by Rust and restored in a local Moodle 5.1, gives the same rows as the Python + PHP build (`scripts/moodle_oracle.sh compare`): sections, activities, question categories, questions, answers, options, dataset definitions, quizzes, slots, grade items, grade categories and rubrics.

- **Plan 2:** the audit in Rust. `validate` (points `P001 P002`, traceability `T001..T004`, sources `V001..V009`, same Spanish messages as Python), the audit `report`, the Moodle XML `bank`, `approve` (the question is appended to `course.toml` as text, keeping the teacher's comments; the course is put back byte for byte if the proposal cannot be marked approved) and `new-question`. Sources are plain text or Markdown: articles `**Art. N.**` or pages separated by form feed; CRLF and a BOM are accepted.
- **Plan 3:** source readers. `FileSources` also reads `.pptx` (slides `s5`, show order, tables and groups, no notes), `.docx` (headings `h3`, found by style name so Spanish Word works; text before the first heading is `h0`) and `.pdf` (pages `p3`, hyphenated words joined, ligatures expanded). A PDF quote in the report carries a note that the text is extracted. A zip with more than 10 000 entries or an entry above 64 MiB, a truncated or non-Office file, a scanned or password-protected PDF are Spanish errors (shown after `Motivo:` in V001), never a crash. Fixtures are built inside the tests; the PPTX output equalled Python's before it was retired. Library choice: `zip` + `roxmltree` for Office, `pdf-extract` (pure Rust) for PDF.
- **Parity with Python:** `validate` prints the same text and exit code on the mini fixture, a broken course and Atlantica; the report and the bank equal the Python ones on the mini fixture and Atlantica except the calculated-question numbers (tests in `crates/infrastructure/tests/{report,moodle_xml,cli}.rs`).

## How to run it
- One command line, `craft`: `cargo run -p moodle-craft-infrastructure --example craft -- COMMAND COURSE.toml ...` with `validate`, `bank --out F.xml`, `report --out F.md`, `mbz --out F.mbz`, `approve PROPOSAL.toml --by NAME [--date D]` and `new-question --id ID --out DIR`. Exit codes: 0 ok, 1 errors in the course, 2 wrong usage.
- Needs the local Moodle (`~/moodle-local`, docker): `scripts/moodle_oracle.sh restore OUT.mbz` prints the new course id; `dump ID` prints normalised rows; `compare A B` shows the difference between two courses (exit 1 when they differ); `delete ID` removes a course.
- The whole-course parity test is ignored by default because it needs Moodle: `cargo test -p moodle-craft-infrastructure -- --ignored`.

## Known differences from the Python build
- **Calculated numbers.** Both builds give each question the same ranges, decimals and item count, and the same build always gives the same numbers, but the numbers themselves differ (different random generator). The oracle compares counts, not values.
- **Teacher text is HTML-escaped**, in the `.mbz` and in the XML bank. A prompt, model answer or feedback with `&`, `<` or `>` shows as typed. The Python build stored it raw.
- **`approve` is stricter:** it refuses a proposal that has no `status = "proposed"` line, and it re-reads the course with the new question before writing it.
- **Numbers in `course.toml`** that do not fit (a question number above 4 billion, a fractional `hours`, `nan`) are a Spanish error; Python wrapped or accepted them.
- **A source status other than `current` or `deprecated`** is an error when the file is loaded (Python accepted any text).
- **Totals.** The course and category totals in Moodle are the sum of the graded items, not `total_points`.
- A `.mbz` of Moodle 5.1 is a gzip-compressed **tar**, not a zip.

## What is not done (plan 4)
- Python and the PHP builder are retired (git history keeps them). Comparisons with Python now read golden files in `crates/infrastructure/tests/reference/`; the oracle test restores the committed Moodle-made backup next to the Rust one.
- **Plan 4, desktop window:** egui app for Windows and Linux, packaging.
- Not tried: restoring in the university's Moodle; a student attempt on the Rust-built quiz in the browser (the quiz rows equal the Python-built course, which was tried).
- **Plan 4:** `crates/desktop`, binary `moodle-craft` (eframe/egui, glow, X11 on Linux; rfd with the portal backend). `model.rs` is a headless `Session` (tested against real files); `ui.rs` only draws. Tabs: Curso, Fuentes (read on a worker thread), Preguntas (cited passage with the fragment highlighted, `application::locate`), Revisión (approve/reject proposals, files re-read before acting), Construir (`build/course.mbz` + `build/report.md`, nothing written when the course has errors). The window reads, reviews and builds; it does not edit the course or write questions (plan 5). The default egui font lacks glyphs such as the check mark, so the window uses words. Windows build is unsigned (see `docs/INSTALL.md`).
- **Plan 4 polish (branch `rust-desktop-polish`):** after a design critique of screenshots: body 15 pt, titles 22 pt, text at least 7:1 contrast in the dark and light themes (a test checks it), no audit codes or English states in the window, the build tab no longer shows the Markdown report (it opens the report and the folder with the system), Approve and Reject wait for the name. System integration: window icon and app id, Linux `.desktop` file and icon in the tarball, Wayland and X11, Ctrl+O, drop a course folder on the window, last course remembered in `%APPDATA%\moodle-craft` or `~/.config/moodle-craft`, plain Spanish for a missing file. Installers (branch `installers`): Windows MSI built with WiX 5 (`packaging/moodle-craft.wxs`, per-machine, Start menu entry, upgrade-in-place) and `.deb` (`scripts/build_deb.sh`); both are installed, run and removed in the `release` workflow. The `.exe` carries its icon (`crates/desktop/build.rs`, `winresource`). Not done: MSIX (needs a signing certificate), system fonts, AppImage, code signing; the 150 % scale and the light theme were not seen on real Windows or Linux desktops.

## Manual check for Valentín (plan 4)

Download the Windows build from the `release` run of the PR, open a real `course.toml` and go through the five tabs; tell me anything that looks cut off or confusing at 150 % scale.

## Manual check for Valentín (plan 3)
No real file of the professor was available while writing the readers, so extraction quality on real material is not measured. Take three real files (one PDF, one Word file, one presentation), write one check per file in a throwaway `course.toml` that cites a sentence you can see in it, and run `craft validate` and `craft report --out report.md`. Read the quoted passages in the report and write down what extraction gets wrong: words glued or split, missing accents, columns read in the wrong order, tables, headings not found (Word), text in images. A scanned PDF is expected to be refused with a reason.
