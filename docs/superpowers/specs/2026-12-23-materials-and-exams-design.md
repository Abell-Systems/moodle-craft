# Course materials, generated documents and auto-graded exams: design

Status: proposed (2026-12-23), awaiting approval. Builds on `2026-12-22-rust-desktop-design.md`.

## Intent

A teacher lives in documents, spreadsheets, slides, PDFs and videos. Today the app takes some of those in, but the course it writes carries none of them (units are empty pages, `files.xml` is empty), and what the teacher reads back is jargon (`.toml`, `.md`, XML, "auditoría"). The course must (1) carry the teacher's own materials, (2) offer generated notes, slides and exams built from the official syllabus, and (3) grade itself: the north star is **maximum automation of assessment**, with the teacher reviewing, never correcting.

## Goals

- A document the teacher marks "Se muestra a los alumnos" enters the Moodle course in its unit.
- The official syllabus (guía docente, a PDF the teacher adds) gives the course structure.
- An AI drafts notes (`.docx`), exams (Moodle quizzes) and slides (`.pptx`) from the teacher's documents; each claim cites its passage; the teacher approves each piece before it can reach students.
- The audit and the build screen say how much of the assessment grades itself.

## Non-goals

- Paper or written exams. "Exams" are Moodle quizzes.
- The app calling an AI or the web. It never fetches the syllabus; the teacher adds it.
- Editing materials inside the app (she edits the `.docx` in Word).
- Transcribing video.

## Anti-goals (failure even if it works)

- Anything reaching students that she did not approve, or an internal document shown by default.
- A generated paragraph with no source passage.
- A course whose grading needs the teacher after the quiz closes without the report having said so.

## Constraints

- No AI or network calls in the app; the only network call stays the updater's.
- Moodle 5.1 `.mbz`; every new activity is checked by restoring it in the local Moodle (`scripts/moodle_oracle.sh`).
- Teacher-facing text in Spanish; code, docs and commits in English; no personal or institution names in tracked files.
- Clean Architecture as today (`domain` has no I/O); tests `should_x_when_y`, no mocks between layers.

## Approaches considered

1. **App calls an AI API itself.** Smooth flow, but needs a paid key, sends documents out and breaks the privacy line. Rejected for now (decision recorded earlier: revisit after the real Claude Desktop test).
2. **Claude drafts through MCP; the app renders and packages (chosen).** Same pattern as questions: Claude sends structured content, the app writes the files and the teacher reviews. Fits the "no AI in the app" rule.
3. **Claude writes finished files itself.** Claude Desktop can produce a `.docx`, but nothing links it to a unit, a source or a review. Rejected: loses traceability.

Chosen: approach 2, in five pieces that each work alone.

## Pieces (in order)

### 1. Materials enter the course
- `course.toml` source gains `student_visible` (default `false`) and optional `unit`.
- The documents list gets a checkbox "Se muestra a los alumnos" and, for visible ones, the unit they go to (Claude proposes it in the draft; she changes it in a table).
- The `.mbz` writes each visible file as a Moodle **File** resource in its unit's section: `files.xml`, `files/<sha1[0:2]>/<sha1>`, resource activity.
- Video: a link (URL activity) is the normal case; a video file is included only below a size limit (proposed 50 MB), otherwise the app says to upload it apart. Videos enter question-checking only through a transcript (`.srt`, `.vtt`, `.txt`).
- Excel (`.xlsx`) becomes a readable source (cells as text) and a deliverable.

### 2. The syllabus as a document
- A source gets `role = "syllabus"`. The course draft takes modules, units and outcomes from it; points and hours come from the teacher (asked in plain words) or the syllabus when it states them.
- The structure is shown to her as a table she can correct, not as a file.
- Open: the real shape of the guía docente is unknown; design the reader against a real example before building.

### 3. Notes (`.docx`)
- MCP tool `propose_material` (`kind = "notes"`, `unit`, title, sections with `heading`, `body`, `cites`), saved as `proposals/materials/<id>.toml`.
- The review shows the notes beside the cited passages; approving writes `materials/<unit>-notes.docx` (OOXML through the `zip` crate already used for reading) and adds it as a visible resource of the unit.
- A section without citations cannot be approved.

### 4. Exams as auto-graded quizzes
- Quizzes are graded (decided), with points taken from the unit's share.
- The audit report and the build screen show **automatic share**: questions Moodle grades itself (multiple choice, numerical, calculated, short answer, true/false) versus manual (essay). Manual questions need a `manual_grading_reason` and appear as exceptions.
- The skill tells Claude to prefer self-graded types and to use calculated questions (random variables per student) where a numeric answer fits; it also helps against AI use.
- Quiz settings default to shuffled questions and answers.
- Open: attempts, time limit and a target automatic share (propose 90%) need the teacher's call.

### 5. Slides (`.pptx`)
- Built from approved notes: one slide per section, citations in the speaker notes. Same review and packaging as notes. Last, because good slides are the hardest and most review-heavy.

## What is left to the builder
Exact TOML keys, the OOXML templates, the Moodle XML for resource and URL activities, the size limit, the layout of the unit table, and the plain-Spanish wording of every new screen.

## Open questions for the teacher
- Is the syllabus PDF downloadable without a login, and what does it contain (outcomes, hours, points)?
- Target share of automatic grading, attempts and time limits per quiz.
- Whether students may download the notes as `.docx` or should get PDF only.

#### Piece 5 decisions (2026-12-24)
- Claude writes the slide text: each notes section may carry `bullets` (at most 6, each at most 160 characters). The teacher reviews them in the same screen as the notes; there is no second proposal.
- Approving the notes also writes `materials/<id>-slides.pptx` (a title slide, then one slide per section that has bullets) and registers it as a visible source of the unit, like the notes. Speaker notes hold the section text and its sources. Without bullets in any section, no slides.
- Not verified here: opening the file in real PowerPoint (no Office available); the reader, python-pptx and the Moodle restore are.
