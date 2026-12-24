# Drafting a course with an AI

Moodle Craft does not call any AI. Instead it ships a small server, **`moodle-craft-mcp`**, that an AI client (Claude Desktop, Claude Code or any client that speaks MCP over stdio) starts. Through it the AI reads the teacher's documents and **drafts** a whole course; the teacher reviews everything in the Moodle Craft window.

## What the AI can and cannot do

| It can | It cannot |
|---|---|
| Read the course, the documents in `sources/` (text, PDF, Word, PowerPoint), search them, see which units and places have no question | Approve a question, accept the course draft, build the `.mbz`, delete or edit `course.toml` |
| `propose_course_draft`: the skeleton (outcomes, sources, modules, units, rubric, points), audited at once | Add a question that fails a check (the quoted fragment must appear word for word in the cited place) |
| `propose_notes`: lecture notes for one unit, every section cited | Publish notes (she approves them) |
| `propose_question`: one question at a time, any type; a failed check comes back in Spanish so the AI can fix it | Read anything outside the `sources/` folder |

Everything the AI sends lands in two places: `course.draft.toml` (the skeleton) and `proposals/*.toml` (one file per question). The window shows both in **Revisión**; the teacher types her name and accepts or rejects. Only then does it enter `course.toml`.

## Privacy

The documents are read **by the AI client you connect**, so their text goes to that provider under its terms. Fine for regulations and teaching material; do not use it for students' data or unpublished exams. Moodle Craft itself sends nothing anywhere.

**Documents for the students.** In the window each added document has "Se muestra a los alumnos" (off by default). Only the marked ones are packed into the course as Moodle files, in the section of their unit (`unit` in the source). Documents over 50 MB stay out, with a warning in the report.

**Syllabus.** The teacher marks one document "Es la guía docente" (the official syllabus, a PDF or Word file; a university syllabus page often has tabs and printing it gives only the open tab, so the teacher pastes the text of every tab into one Word document; the app never fetches it). `list_source_files` flags it with `syllabus: true`, and the AI builds the skeleton from it (outcomes, modules, units, hours) and asks for the points in plain words unless the syllabus gives percentages.

**Graded quizzes.** A module's `quiz_points` makes its quiz count (2 attempts, highest grade, timed: `quiz_minutes`, or worked out from the questions; `quiz_draw` makes each unit draw that many random questions from its pool; `quiz_attempts`, `quiz_open` and `quiz_close` set attempts and the opening window; `hide_ai_prompt` hides an instruction for AI assistants, off by default); the rubric covers the rest. The report has a "Corrección automática" section and the audit warns (Q101) when under 90 % of the quiz grades itself (only essays need a person).

**New documents.** Once the course exists, the window adds every document that appears in `sources/` to `course.toml` as a source (id from the file name, today as version) within two seconds. That changes nothing for the students, so it needs no approval and the AI does not re-propose the draft for it.

**Notes.** When the teacher asks, the AI sends `propose_notes` for one unit: a title and sections, each citing her documents with the same word-for-word check as a question. Nothing is saved if a cite fails. She reads each section beside the cited passage in the window and approves with her name; only then `materials/<id>.docx` is written, registered as a source of the unit and shown to the students. A section may carry `bullets` (at most 6 lines of 160 characters): approving also writes `materials/<id>-slides.pptx`, one slide per section with bullets and the section text plus sources in the speaker notes.

**Excel and videos.** `.xlsx` workbooks are read sheet by sheet (place `x1`, `x2`…) and `.srt`/`.vtt` transcripts by minute (`m0`, `m12`…). A video itself is never read: the teacher adds its link (paste an address) and, to ask questions about it, its transcript.

## Connect

In the window, **Herramientas > Conectar una IA…** (it also shows when you start a new course) has one button, **Conectar con Claude**. It adds Moodle Craft to Claude Desktop's settings file (every other entry stays, and the old file is kept as `claude_desktop_config.json.bak`); then Claude Desktop must be closed completely and opened again. It is needed once: the server follows the course open in the Moodle Craft window (`current-course.txt` in the config folder), so it works for every course.

By hand, for another client:

- **Claude Desktop** (Windows: `%APPDATA%\Claude\claude_desktop_config.json`; the Microsoft Store build keeps it under `%LOCALAPPDATA%\Packages\Claude_*\LocalCache\Roaming\Claude`): add under `mcpServers`:
  ```json
  { "mcpServers": { "moodle-craft": {
      "command": "C:\\Program Files\\Moodle Craft\\moodle-craft-mcp.exe",
      "args": [] } } }
  ```
- **Claude Code:** `claude mcp add moodle-craft -- /usr/bin/moodle-craft-mcp`
- A fixed folder instead of the window's course: pass it as the argument (`moodle-craft-mcp "/home/you/My course"`).

Put the documents in the course folder's `sources` subfolder first.

## What to ask

> Read the documents in the sources folder and prepare the course: propose the course draft first. When I have accepted it, write questions for every unit and criterion: numerical and calculated problems, multiple choice, true/false and open case questions. Quote the documents exactly.

The server hands the AI its working instructions when it connects (the text of the skill below), and the AI starts by calling `get_format_guide`.

## The skill

`skills/moodle-craft-course/SKILL.md` teaches the AI how to work (order, what makes a good question, how to talk to the teacher); the format itself stays in `get_format_guide`. A test keeps it in step with the server's tools. Clients that connect through the one-click button get the same text as the server's instructions, so installing the skill by hand is only needed to have Claude load it as a skill.

- **Claude Code:** copy the folder `skills/moodle-craft-course` into `~/.claude/skills/` (or `.claude/skills/` in the course folder).
- **Claude Desktop / claude.ai:** zip that folder and upload it in Settings > Capabilities > Skills.

## For developers

`crates/mcp`: newline-delimited JSON-RPC 2.0 over stdio, no async runtime. stdout carries only protocol messages. Tools: `get_format_guide`, `get_course`, `list_source_files`, `read_source`, `search_sources`, `list_gaps`, `list_proposals`, `propose_course_draft`, `get_course_draft`, `propose_question`. A test pins this exact list: adding a tool that approves or builds is a deliberate decision, not an accident.

---

## Para Valentín y la profesora (en español)

La aplicación guía paso a paso: en cada pantalla dice qué hacer y avanza sola cuando lo detecta.

1. **Inicio:** escribe el nombre del curso y pulsa **Crear un curso a partir de mis documentos** (se crea en Documentos\Moodle Craft).
2. **Tus documentos:** arrastra los PDF, Word y PowerPoint a la ventana, o pulsa **Elegir documentos…**
3. **Conecta Claude** (solo la primera vez): instala y abre Claude Desktop, pulsa **Conectar con Claude** y reinicia Claude Desktop.
4. **Pídele a Claude el curso:** copia la frase que muestra la aplicación y pégasela a Claude. La pantalla cambia sola cuando llega la estructura del curso; léela y acéptala con tu nombre.
5. **Pídele las preguntas:** otra frase. Cuando llegan, la aplicación las enseña de una en una, con el texto de tu documento resaltado: **Está bien**, **Dejar para luego**, **Pedir un cambio…** (descarta la pregunta y prepara el mensaje para Claude) o **Descartar**.
6. **Crea el archivo para Moodle** y súbelo: Más > Reutilización de curso > Restaurar. Para ver las pestañas detalladas: menú **Ver**.

Recuerda: la IA que conectes lee tus documentos; no uses esto con datos de alumnos.
