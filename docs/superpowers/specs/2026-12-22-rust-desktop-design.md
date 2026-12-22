# moodle-craft as a Rust desktop app: design

> Status: draft for Valentín's approval (2026-12-22). **Decided** = said by Valentín. **My call** = proposed by Claude, open to correction.

## 1. Intent and why
A university economics professor must be able to build a Moodle course from her own materials (PDFs, slides, documents, some regulations) and load it into Moodle, **without a terminal, Python or hand-edited files**, with every question traceable and every AI-drafted item approved by a person. Today's tool (Python, TOML, Markdown report, Docker+PHP to build the course) works for Valentín but not for her. **Decided.**

North star (decided): minimum teacher work; a course that runs by itself for students; maximum protection against students using AI (per-student numbers with `calculated` questions are the main tool).

## 2. Users
- **Final user (decided):** the professor. Not a programmer. Spanish speaking.
- **Operator during the pilot (decided):** Valentín runs the tool; the professor reviews and corrects drafts. The app must still be usable by her alone later.

## 3. Goals, non-goals, anti-goals
**Goals**
1. One executable, Windows and Linux, double-click to open, nothing to install. **Decided.**
2. Native desktop window. **Decided.**
3. Output is the **complete course backup (`.mbz`)**: sections, pages, rubrics, the question bank (with categories per unit), one practice quiz per module with review options that hide answers. Restorable in one step. **Decided.**
4. Read sources directly: PDF, `.pptx`, `.docx`, text and Markdown, citing them by page, slide, heading or article. **Decided** (reading natively instead of manual conversion).
5. Keep what the Python tool already proves: points and outcome validation, checks that a cited fragment appears literally, question types essay, short answer, multiple choice, true/false, numerical and calculated, `original` questions without source, the audit report, approval records.
6. Every AI-made proposal enters only with a person's approval, recording model, date, input and approver (unchanged).

**Non-goals (first version)**
- Calling any AI service from the app (proposals come from outside, as today). **My call.**
- Web version, accounts, hosting, sync.
- Reading equations or charts drawn as images.
- Talking to a running Moodle (no web-service import). The app only writes files.
- Multiple-answer multiple choice, units, several numeric parts.

**Anti-goals**
- A course whose questions look sourced but are not (the report keeps showing how many have no source).
- An interface that hides what the AI did and what the person did.
- A `.mbz` that restores with errors or silently drops content.

## 4. Constraints
- Moodle version: the `.mbz` format depends on the Moodle version. The local test Moodle is 5.1 (backup version `2025100600`). **The Moodle version of the professor's institution is unknown** and decides which formats we must emit. Open question 1.
- Restoring a `.mbz` needs rights the university role probably lacks. This does not affect the pilot (local Moodle) and matters only for production.
- No network access, no personal data in the repo, fictional data in tests. Text shown to the professor is Spanish; code, docs and commits are English.
- The Python tool and its 126 tests are the specification: the Rust version must give the same validation results, the same report content and the same question bank XML for the Atlantica example. One exception: the numbers of `calculated` questions come from Python's random generator, which Rust cannot reproduce. Parity there means the same ranges, count and determinism (same question number gives the same numbers), not the same values. (My call.)

## 5. Approaches considered
**Where the code lives**
| Option | Trade-off | Outcome |
|---|---|---|
| **A. Cargo workspace inside this repo** | Python stays as reference until parity, then is deleted; fixtures and example already here | **Chosen** |
| B. New repository | Cleaner, but loses side-by-side comparison | Discarded |

**Window library**
| Option | Trade-off | Outcome |
|---|---|---|
| **egui** | One static executable on both systems; plain look; forms and the report are workable | **Chosen** |
| Slint | Nicer forms; own UI language, licence to review | Discarded for now |
| Tauri (web UI in a window) | Most polished; on Linux needs `webkit2gtk`, so not a single file | Discarded |

**Order of work**
| Option | Trade-off | Outcome |
|---|---|---|
| **Spike the `.mbz` first, then port the core, then the window** | The riskiest part decides feasibility and is learned early | **Chosen** |
| Core first, `.mbz` last | Safer to write, but a failure in the backup format would come after most of the work | Discarded |

## 6. Design
### 6.1 Structure (my call; dependencies point inward)
Cargo workspace, one crate per layer:
- `domain`: course, modules, units, rubrics, questions (all types), sources and locators, checks, issues. No I/O.
- `application`: validation (points, traceability, source checks, coverage), approval of proposals, audit report content, calculated-question datasets. Ports (traits) for reading sources, reading and writing the course file, and writing the package.
- `infrastructure`: TOML course file, source readers (text/Markdown, PDF, PPTX, DOCX), Moodle XML question bank writer, `.mbz` writer (zip of XML).
- `desktop`: the egui app and the only `main`.

Tests are named `shouldXWhenY`; mocks only at the ports (filesystem), never between layers. Per the Engineering Constitution.

### 6.2 The course file (my call)
Keep `course.toml` exactly as the Python tool reads it, so the same file and the Atlantica example are the golden test, and the file stays readable and versionable in git. The app edits it through forms; the professor never sees it. To keep comments and ordering when the app saves it, use an editing-preserving TOML library (`toml_edit`). (My call.)

### 6.3 What the window does (my call, first version)
1. **Course**: name, modules, units, points; shows the points check live.
2. **Sources**: add files; each is read and its places (pages, slides, headings, articles) listed.
3. **Questions**: list, filter by unit and status; edit by question type; the cited passage is shown with the fragment highlighted next to the answer. Calculated questions show a worked example.
4. **Review**: proposals waiting for approval; approve or reject with the approver's name; nothing enters the course without it.
5. **Build**: validate, then write `course.mbz` and the audit report (shown in the window and saved as a file).

No screen designs are fixed yet; they are for the plan to settle, with the professor looking at them.

### 6.4 The `.mbz` writer (my call)
Write the XML files Moodle itself produced for the Python-built course (230 files, about 20 KB for the example) and check each version by restoring it in the local Moodle 5.1 with the command-line restore. The existing `moodle/build_course.php` and its output are the reference for what must appear. Only the content the tool produces is written; everything else uses Moodle defaults.

### 6.5 Source reading (my call)
- Text and Markdown: articles (`**Art. N.**`), headings, or pages by form feed.
- PPTX: slides in show order, text of shapes and tables.
- DOCX: paragraphs grouped under headings. A place is cited as `h<N>`, the N-th heading in document order (`h3`), and the report shows the heading text next to it, because heading names can repeat. (My call.)
- PDF: text per page. Text extracted from a PDF is imperfect (hyphenation, columns, formulas), so the check normalises whitespace and hyphenation and the report says when a source is a PDF.
The literal-fragment check is the same everywhere; where a format cannot guarantee exact text, the report says so instead of claiming verification.

## 7. What is left for whoever builds it
- Screen layouts and wording, to be tried with the professor.
- Exact choice of PDF, DOCX and zip crates, after a quick try on real files of hers.
- The full list of `.mbz` files and fields that Moodle 5.1 requires, taken from the reference backup.
- Windows build: cross-compilation or CI, and how the binary is signed or distributed (Windows may warn about unsigned programs).
- What the Python removal at parity looks like (docs, CI, `CLAUDE.md`).

## 8. Open questions for Valentín
1. Which Moodle version does the professor's institution run? It decides the `.mbz` format version.
2. Is her institution's Moodle in Spanish only? (The test Moodle is.)
3. Do you want the app to also save the audit report as a file she can print, or is the in-window view enough? (My call: both.)
