# Spec format

A course is one `course.toml` plus a `sources/` folder with the documents (Markdown) that questions are checked against.

## Keys

| Table | Keys |
|---|---|
| top level | `name`, `total_points`, `outcomes` (list of learning-outcome ids) |
| `[[sources]]` | `id`, `file` (relative to `course.toml`), `version`, `status` (`current` or `deprecated`) |
| `[[modules]]` | `id`, `name`, `hours`, `points`, optional `exercise_points` (part of `points` that is not the rubric) |
| `[[modules.units]]` | `id`, `title`, `outcomes`, `evidence_for` (names of the rubric criteria this unit gives evidence for) |
| `[[rubrics]]` | `id`, `name`, `module` (a module id) |
| `[[rubrics.criteria]]` | `name`, `points` |
| `[[questions]]` | `n`, `prompt`, `kind`, `answer`, `unit`, `criterion`, `checks`; optional `origin`, `approved_by`, `approval_date`, `model`, `proposed_on`, `input`, `type`, `accept`, `options`, `correct`, `value`, `tolerance`, `formula`, `variables`, `decimals`, `items` |

- A **source** is a file listed in `[[sources]]`. What it can be, and how a check points inside it:
  - A **text with articles** (`.md` or `.txt`): each article starts with `**Art. 12.**` and is cited by its number (`12`, `12a`).
  - A **text with pages** (`.txt`): pages are separated by a page break, as `pdftotext book.pdf book.txt` writes them. A page is cited as `p3`.
  - A **PDF** (`.pdf`): read directly, no conversion. Each page is cited as `p3`, counting every page (a blank page keeps its number). Words split by a hyphen at the end of a line are joined and ligatures (`ﬁ`) are expanded, so a fragment typed by a person matches. The text is *extracted*, so the report adds a note under every passage quoted from a PDF: check the quote against the original. A scanned PDF (pictures of pages) has no text and is refused with a reason; so is a password-protected one. The Rust tool only; the Python reference tool reads text and `.pptx`.
  - A **presentation** (`.pptx`): each slide is cited as `s5`, counting in the order of the slide show. Text boxes, grouped shapes and tables are read; notes, images and charts are not, and a formula drawn as a picture cannot be cited.
  - A **Word file** (`.docx`): each heading (`Heading 1`, `Título 2`, `Title`… or a style based on one of them) starts a section, cited as `h3` (the third heading in the document; an empty heading counts) and called "apartado 3" in the report. Text before the first heading is `h0`. Paragraphs in tables and text boxes and the text of Word equations are read (an equation drawn as a picture is not). The Rust tool only.
- A **check** is the text `"source#article#fragment"`: the source id, the place (`12` for an article, `p3` for a page, `s5` for a slide, `h3` for a Word heading) and a piece of text that must appear in that place. Bold and line breaks are ignored.
- A question of kind `original` is one whose answer does not come from a source (for example a numerical problem you wrote). It needs no `checks`; the report says so and the person who approves it must check the answer by hand. If it does list `checks`, they are verified as usual.
- A question of kind `absent` uses `"ABSENT#-#fragment"`: the fragment must **not** appear in any source. This only proves that those exact words are missing; a source may cover the topic in other words, so pick the fragment with care.
- A question of kind `deprecated` must cite a `deprecated` source; any other kind may not cite one.
- `approve` writes `origin`, `approved_by`, `approval_date`, `model`, `proposed_on` and `input` for you. They are plain text: the tool does not prove who wrote them. The history of `course.toml` in git is the independent record, so keep the course under git.
- `type` chooses how Moodle asks and grades the question:
  - `essay`: free text, graded by hand. The default when there is no `accept`.
  - `shortanswer`: needs `accept`. The default when there is one.
  - `multichoice`: `options = ["a", "b", "c"]` and `correct = 2` (the number of the right option, from 1). One right answer; Moodle shuffles the options.
  - `truefalse`: `correct = true` or `false`.
  - `numerical`: `value = 19` and optionally `tolerance = 0.5` (how far a reply may be and still be right).
  - `calculated`: a problem whose numbers change for each student. Write the numbers in the `prompt` as `{name}`, declare each one in `variables = { salary = [1500, 3000], days = [4, 15] }` (minimum and maximum), and give the right answer as a `formula = "{salary} * 12 / 365 * {days}"`. Only numbers, `{variables}`, `+ - * / **` and parentheses are allowed. `decimals` (default 1) sets the decimals of the variables, `items` (default 10) how many sets of numbers Moodle can hand out, and `tolerance = 0.01` accepts an answer within 1 % of the right one. The numbers are generated from the question number, so building twice gives the same numbers. The report shows the formula and a worked example using the numbers of the first set.
- `accept` lists the texts Moodle marks correct on its own (`*` matches any text, case ignored): `["*15*", "*quince*"]`. `answer` is an explanation for the report and is never matched. A question without `accept` is imported as an essay that a person grades, with `answer` shown to the grader.
- A criterion is identified by its **name**: write it exactly the same in the rubric, in `evidence_for` and in `criterion`.
- Sources are Markdown with one paragraph per article, in the form `**Art. 12. Title.** text`.

## Example

```toml
name = "Mini course"
total_points = 100
outcomes = ["LO1", "LO2"]

[[sources]]
id = "convention-2026"
file = "sources/convention-2026.md"
version = "2026"
status = "current"

[[sources]]
id = "convention-2024"
file = "sources/convention-2024.md"
version = "2024"
status = "deprecated"

[[modules]]
id = "m1"
name = "Module 1"
hours = 20
points = 60

[[modules.units]]
id = "1.1"
title = "Unit 1.1"
outcomes = ["LO1"]
evidence_for = ["Colección y preparación", "Búsqueda y uso", "Citas y fuentes"]

[[modules.units]]
id = "1.2"
title = "Unit 1.2"
outcomes = ["LO1"]
evidence_for = ["Informe y verificación", "Mantenimiento y limitaciones"]

[[modules]]
id = "m2"
name = "Module 2"
hours = 10
points = 40

[[modules.units]]
id = "2.1"
title = "Unit 2.1"
outcomes = ["LO2"]
evidence_for = []

[[rubrics]]
id = "r1"
name = "Rubric 1"
module = "m1"

[[rubrics.criteria]]
name = "Colección y preparación"
points = 12

[[rubrics.criteria]]
name = "Búsqueda y uso"
points = 12

[[rubrics.criteria]]
name = "Citas y fuentes"
points = 12

[[rubrics.criteria]]
name = "Informe y verificación"
points = 12

[[rubrics.criteria]]
name = "Mantenimiento y limitaciones"
points = 12

[[questions]]
n = 1
prompt = "¿Cuántos días me corresponden si me caso?"
kind = "normal"
answer = "15 días naturales (convenio art. 2)"
unit = "1.1"
criterion = "Citas y fuentes"
checks = ["convention-2026#2#quince días naturales"]

[[questions]]
n = 2
prompt = "¿Cuántos días da el convenio de 2024 por matrimonio?"
kind = "deprecated"
answer = "10 días, pero el convenio de 2024 está derogado"
unit = "1.1"
criterion = "Citas y fuentes"
checks = ["convention-2024#2#diez días naturales"]

[[questions]]
n = 3
prompt = "¿Cuál es el salario base del grupo 3?"
kind = "absent"
answer = "No encontrado: las tablas salariales no están en las fuentes"
unit = "1.2"
criterion = "Búsqueda y uso"
checks = ["ABSENT#-#salario base"]
```
