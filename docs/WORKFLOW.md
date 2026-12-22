# Workflow: adding a question

> The Rust tool does the same: replace `python3 -m moodle_craft` with `cargo run -p moodle-craft-infrastructure --example craft --` (see `docs/RUST-STATUS.md`). The Rust tool also reads `.pdf` and `.docx` sources directly; the Python tool reads text and `.pptx` only.

For a teacher working alone. You need no programming, only a terminal and a text editor.

## Before you start
1. Install **Python 3.12 or newer** (`python3 --version` must show 3.12 or higher). Nothing else is installed.
2. Open a terminal in the folder of this tool. All commands below run from there.
3. `course.toml` is your course file. To practise, use `examples/atlantica-studio/course.toml` and copy it first, so the original stays untouched.

## The steps
1. **Create a template.**
   `python3 -m moodle_craft new-question course.toml --id my-question --out proposals`
   It creates the `proposals` folder if needed and writes `proposals/my-question.toml` with the next free question number. The comments at the top list the units, rubric criteria and sources you can use.
2. **Fill it in.** Open that file in a text editor and change `prompt`, `answer`, `unit`, `criterion`, `checks` and, if you want, `accept`. See the example below.
3. **Approve it.**
   `python3 -m moodle_craft approve course.toml proposals/my-question.toml --by "Your name"`
   If a check fails, **nothing is changed**: the message gives a code and the reason (table below). Fix the file and run the same command again. If everything passes, it prints `Pregunta añadida al curso.`
4. **Validate the whole course.** `python3 -m moodle_craft validate course.toml`. The last line must say `0 error(es)`. Warnings do not block, but read them.
5. **Generate the question bank.** `python3 -m moodle_craft bank course.toml --out bank.xml`, then in Moodle: Question bank, Import, format Moodle XML.
6. **Read the audit report.** `python3 -m moodle_craft report course.toml --out report.md`. Errors come first; then every question with its origin and checks; then the articles no question covers.

## A complete question
```toml
id = "my-question"
model = "autor"
date = "2026-12-21"
input = "Where the question comes from"
status = "proposed"

[question]
n = 18
prompt = "¿Cuántos días me corresponden si me caso?"
kind = "normal"
answer = "15 días naturales (convenio art. 12 a)"
unit = "3.4"
criterion = "Búsqueda y uso"
checks = ["convention-2026#12#quince días naturales"]
accept = ["*15*", "*quince*"]
```
- `answer` is the explanation that appears in the report. Moodle never compares a student's reply with it.
- `accept` is optional. These are the replies Moodle marks correct on its own, and `*` stands for any text. `"*15*"` accepts "15 días" and also "150". **Without `accept`, the question is imported as an essay and you grade it by hand.**
- `model` and `input` say who produced the draft and from what. If an AI wrote it, write its name in `model`; the default `autor` means you wrote it.
- `kind` is `normal`, `absent` (not in the sources: `checks = ["ABSENT#-#fragment"]`), `deprecated` (cites a repealed source on purpose) or any other label you use for tricky cases.

## What the checks prove
A check only proves that the fragment **appears word for word** in that article. It does not prove the fragment supports your answer. Choose a fragment that contains the fact itself, as in the example, and reread each question before approving it. You are the one who vouches for it.

## Common mistakes
- **Quotes inside text.** Inside `"..."`, write a quote as `\"`. A bare `"` breaks the file; the message is `no es un TOML válido`. Undo the last edit you made.
- **`no es un TOML válido`.** Look for a missing closing `"` or `]`, or a line that is not `key = value`.
- **Wrong number or name.** `unit` and `criterion` must be written exactly as in the comments of the template, accents included.
- **Places in a source.** Use `12` (or `12a`) for an article, `p3` for page 3 of a PDF (or of a text with pages), `s5` for slide 5 of a presentation, `h3` for the third heading of a Word file.
- **`Ya existe la pregunta N`.** Change `n` to a free number.
- **`ya está en estado «approved»`.** That proposal was already added; create a new one.

## Codes

| Code | Meaning |
|---|---|
| P001 | Module points do not add up to the course total |
| P002 | A rubric does not add up to its module's points (minus `exercise_points`) |
| T001 | A learning outcome has no unit |
| T002 | A rubric criterion has no unit giving evidence for it |
| T003 | A question points to a unit or criterion that does not exist |
| V001 | The cited source does not exist or cannot be read |
| V002 | The cited article is not in the source |
| V003 | The fragment is not in the article |
| V004 | The question has no checks (unless its kind is `original`) |
| V005 | An `absent` question: the fragment does appear in a source |
| V006 | A non-`deprecated` question cites a deprecated source |
| T004 | Two rubric criteria have the same name |
| V007 | Warning: the fragment is shorter than 6 characters, so it proves little |
| V008 | Warning: a source has no recognisable articles (articles must start with `**Art. N.**`) |
| V009 | A `deprecated` question cites no deprecated source |
