# Moodle Craft 0.3.7: guided flow (home to "Tu curso está listo")

Method: read of `crates/desktop/src/ui/guide_view.rs`, `ui.rs` and `guide.rs`, plus the Linux screenshots taken while building. Not observed: Windows 11, a real Claude Desktop, any real user. Findings marked *(code)* come from reading the code, not from watching someone use it.

## Anti-Pattern Verdict
Minor issues. No deception or manipulation. One unintentional dark nudge: in the question review the biggest, first, primary-coloured button is "Está bien", one click and no undo, next to the destructive one. The review is the product's safety mechanism, so the design leans toward rubber-stamping.

## Priority Issues

### Critical

**The reviewer's name field disappears after the first letter** *(code)*. `review_questions` shows the name field only while `review.name.trim()` is empty. The field is bound directly to that string, so the next frame after typing "M" renders the first question and the field is gone. The approver is recorded as "M" (or whatever one keystroke gave), which defeats the traceability the whole product is built on. Heuristic: error prevention. Change: edit a separate buffer and commit it with an explicit "Empezar" button (Enter also works), then show the name as a small "Revisas como: …  Cambiar" line.

**The handoff to Claude cannot be diagnosed by the teacher.** This is the step with the most hidden requirements and the least information.
- The "ciérralo del todo y ábrelo de nuevo" hint is shown only if `connect_message` is `Ok` in this run; close and reopen the app and it is gone, though the restart is still needed.
- Claude Desktop asks permission the first time it uses each tool; the app never says so, and a teacher who clicks "Denegar" gets a silent stall.
- The wait screen says "Esperando a Claude…" with a spinner; it cannot tell "not connected", "connected but never called" and "working".
- When Claude finishes, the screen changes while the teacher is in another window, with no cue (no title flash, no notification).
Heuristics: visibility of system status; help users recover from errors. Change: show the restart and permission instructions on every Claude step, as a short numbered list; show a "Claude ha hablado con Moodle Craft hace X s" line from the last MCP request so the teacher can see it is alive; flash the taskbar entry or play a sound when the step changes.

### Major

**"Está bien" and "Descartar" cannot be undone and sit side by side** *(code)*. Both are 46 px tall, one click, no confirmation, and the next question replaces the card instantly. After 30 questions a double-click or a misplaced click throws away good work or approves a question not read. Change: undo for the last decision ("Deshacer", visible for the next question), a small confirmation line ("Aprobada ✓") and "Descartar" visually quieter than the other three.

**Asking for a change on the last pending question loses its own feedback** *(code)*. After discarding the last pending question, `pending` becomes 0 and the step moves to "Crea el archivo para Moodle" ("Todas las preguntas están revisadas"). The green "He copiado el mensaje: pégaselo a Claude" lives in `review_questions` and is no longer drawn. The teacher can build a course that is missing the question she asked to replace. Change: keep a "Esperando la nueva versión de «p7»" state until the proposal arrives or the teacher cancels it.

**Step 1 gives no list of documents and moves on after the first one** *(code)*. `next_step` leaves `Documents` as soon as one file exists. The message "He añadido N documento(s)" is drawn only in the documents step, so it is never seen. Files added by mistake cannot be seen or removed; a scanned PDF with no text is not detected. Change: list the documents with a quick text check ("sin texto: es un escaneo") and a "Quitar"; advance only on "Continuar".

**The upload instructions are probably wrong for Moodle 5.1, and warnings are shown in green** *(code)*. "Administración del curso > Restaurar" is the Moodle 3 wording; since 4.x the path is Más > Reutilización de curso > Restaurar. Verify in the local Moodle and fix. The line "N aviso(s) · M pregunta(s) sin documento de apoyo" is always green, even when N is not 0, and does not say what to do about warnings. Heuristic: match between system and real world. Change: correct path with the wording Moodle shows; amber with the count and a "Qué hacer" link when warnings exist.

**The app never says what leaves the computer.** The home text says an AI writes the course. It does not say the teacher's documents go to Claude (Anthropic) through the teacher's own account, that this app makes no network calls except the update check, or that nothing about students is involved. A professor at a university will ask. Change: two plain lines on the home screen and in the connect step.

**Reviewing 35 questions is slow by design** *(code)*. The action buttons are at the end of the scrolled card, so a long passage pushes them below the fold at 700 px high and every question needs a scroll. No keyboard shortcut for approve, later, discard. Change: pin the four buttons in a bottom panel, add shortcuts (Intro to approve, with the key shown on the button).

**Fixed widths larger than the minimum window** *(code)*. `GUIDE_WIDTH` is 760 and the main buttons 420 to 280; the window can shrink to 640 wide. The scroll area is vertical only, so the right side is clipped. Change: use `min(available, 760)`.

### Minor
- **Orientation text is the weakest text on the screen.** "Pregunta 4 de 35" and "Curso: …" use the weak (grey) style at 15 px, and "Paso x de 5" sits inside the progress bar. For a reader in their 50s this is the "where am I" cue. Make it body size, normal contrast.
- **Same action, different words.** The structure is "Aceptar la estructura"; a question is "Está bien" here and "Aprobar" in the detailed tabs; "Descartar" appears in three places with three meanings (structure, question, "Descartar y copiar el mensaje"). Pick one verb per meaning.
- **"No hay una versión nueva (o no he podido consultar GitHub)"** is vague and names a service the teacher does not know. Say "No he podido comprobarlo; sin conexión no se puede".
- **"aviso(s)", "pregunta(s)", "documento(s)"** read as unfinished text. Use real plurals.
- **"Abrir un curso que ya tengo"** opens a folder dialog; the teacher does not know the course is a folder. Remember the last courses and list them on the home screen.
- **Where the course lives is never said** when it is created (a folder in Documents). Say it once.
- **No hover feedback on the drop zone.** `hovered_files` is not read.

### Cosmetic
- The column is left-aligned at 760 px in a 1000 px window; centring would look finished.
- The update banner uses amber, the colour used elsewhere for "check this"; use a neutral colour.
- "Uso otro programa de IA" leads to a JSON block; fine for the rare technical user, but it looks like a normal choice next to the Claude button.

## Heuristic Verdicts
- Visibility of system status: broken (the Claude handoff cannot be diagnosed).
- Match between system and real world: strained (outdated Moodle path, "GitHub", "(s)").
- User control and freedom: broken (no undo for approve or discard; no going back to an earlier step).
- Consistency and standards: strained (Aceptar / Está bien / Aprobar; Descartar x3).
- Error prevention: broken (name field vanishes; adjacent destructive button).
- Recognition rather than recall: strained (restart hint lost after reopening).
- Flexibility and efficiency of use: broken for the review (no shortcuts, buttons below the fold).
- Aesthetic and minimalist design: holds (one task per screen).
- Help users recognize, diagnose and recover from errors: strained (stalls explained only after 2 minutes).
- Help and documentation: strained (no privacy text, no "what do I do with warnings").

## Cognitive Walkthrough Results
Task: "from a folder of PDFs to a course in Moodle", as a first-time, non-technical teacher.

| Step | Motivation | Visibility | Understanding | Feedback | Finding |
|---|---|---|---|---|---|
| Add documents | yes | yes | yes | **no** | Step 1 has no list and moves on by itself |
| Connect Claude | yes | yes | yes | partial | Claude handoff cannot be diagnosed |
| Ask Claude for the course | yes | **no** | yes | **no** | Claude handoff cannot be diagnosed |
| Type reviewer name | yes | **no** | yes | **no** | Name field disappears after the first letter |
| Review a question | yes | partial | yes | **no** | Undo; buttons below the fold |
| Ask for a change on the last question | yes | yes | yes | **no** | Feedback lost; build offered too early |
| Upload to Moodle | yes | yes | **no** | **no** | Upload instructions likely outdated |

Failures (two or more "no"): ask Claude for the course, type the reviewer name, last-question change, upload to Moodle.

## Positive Findings
- One task per screen, large type, one main button, plain Spanish with no mention of files, folders or JSON.
- The passage the question rests on is shown highlighted next to the answer; this is the product's real argument and the card gets it right.
- "Está bien" is disabled with the reason in red when a question cannot be approved yet.
- The slow-wait hint after two minutes, and the detailed tabs hidden behind a menu.
- The step is derived from what exists on disk, so closing the app mid-way and returning works.

## Recommended Actions
1. The reviewer's name field disappears after the first letter
2. The handoff to Claude cannot be diagnosed by the teacher
3. "Está bien" and "Descartar" cannot be undone and sit side by side
4. Asking for a change on the last pending question loses its own feedback
5. The upload instructions are probably wrong for Moodle 5.1, and warnings are shown in green
6. Step 1 gives no list of documents and moves on after the first one
7. The app never says what leaves the computer
8. Reviewing 35 questions is slow by design
9. Fixed widths larger than the minimum window
10. The minor and cosmetic items

## Status (0.3.8)
Fixed: reviewer name box (explicit "Empezar"), Claude-step reminders (restart, permission) on every visit, "waiting for a change" note instead of a silent build, confirmation before discarding (instead of undo), Moodle 5.1 upload path, warning colours and plurals, privacy line on the home screen, widths that fit narrow windows, "Pregunta N de M" at body size.
Not done yet: undo for approvals, a live "Claude called us" indicator and a cue when the step changes, document list with removal, pinned action buttons and shortcuts, the minor and cosmetic items. The upload path still needs a check in a real Moodle 5.1.

## Status (0.3.9)
Also fixed: document list with "Quitar" and an explicit "Continuar" in step 1, drop-zone hover text, review buttons pinned at the bottom with Ctrl+Enter to approve.
Still open: undo for approvals, a live "Claude called us" indicator and a cue when the step changes, a text check of added documents (scans), the minor and cosmetic items.

## Status (0.3.10)
Also fixed: the waiting line on the Claude steps says whether Claude has connected or is working (the AI server leaves two marker files the window reads).
Still open: undo for approvals, a cue when the step changes, a text check of added documents (scans), the minor and cosmetic items.

## Status (materials in the course)
New: each added document has "Se muestra a los alumnos" (off by default); marked documents travel in the course as Moodle files, and the build step says how many.
Open: with three or more documents, "Continuar" falls below the fold of the default window.

## Status (Excel and video links)
New: Excel workbooks and video transcripts (`.srt`, `.vtt`) are accepted as documents; video links are added by pasting an address (step 1 and the build step) and go into the course as links. The drop zone shrinks once documents are added so the list and the links stay in view.

## Status (syllabus)
New: next to each document, "Es la guía docente" marks the official syllabus; Claude reads it first and drafts outcomes, modules and units from it. Not done: a table of the structure she can correct (she corrects through Claude for now); the reader is untested against a real syllabus.

## Status (graded quizzes)
New: `quiz_points` per module; the quiz counts, with 2 attempts and the highest grade; the report shows the automatic share and the audit warns below 90 %. Verified by restoring in Moodle 5.1. Not done: the build screen does not show the share (only the warning list); no per-question reason for manual grading; attempts and time limit are not configurable.

## Status (notes)
New: notes proposed by Claude (`propose_notes`) are reviewed in a new step with each section beside the passage it cites; approving writes a Word file into the unit and shows it to the students. Verified by restoring in Moodle 5.1. Not done: editing the notes in the app (she edits the Word file), asking for a change on notes (discard and ask Claude again), a notes list on the build step, slides.
