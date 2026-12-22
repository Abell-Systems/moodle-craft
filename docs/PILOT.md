# Pilot with the teacher: success criteria

**North star:** minimum work for the teacher, a course that runs by itself for the students, maximum protection against students answering with AI.

**Roles in the pilot:** Valentín directs and runs the tool (terminal, TOML, Moodle). The teacher **corrects**: she reads the drafts and tells him which are right and which are not. She does not write questions or run commands. Valentín records her decisions with `approve`.

## Who the end user is
A **university economics professor**, not a programmer. Her materials are PDFs, slides, documents and some regulations. Today she writes numerical problems, multiple choice / true-false, and open case questions; she does not write questions answered by looking up a text.

What this means for the tool:
- She cannot be asked to use a terminal or edit TOML. Until there is an interface, Valentín operates the tool and she only reviews.
- The source model (numbered articles, literal fragments) comes from a legal example. It fits regulations, not PDFs, slides or equations.
- Question types are short answer and essay only. Her types map to Moodle `multichoice`, `truefalse`, `numerical` and `calculated`, none of which exist yet.
- `calculated` questions (different numbers for each student) are the strongest defence against students using AI, and the natural fit for economics. They exist now; see `docs/SPEC-FORMAT.md`.

## Success
The pilot succeeds when **a course is loaded in Moodle and works**, ideally improving material that already exists. Measured in this order:

| # | Criterion | How it is checked | Status |
|---|---|---|---|
| 1 | The generated question bank and course structure load without errors in a Moodle | Valentín imports `bank.xml` and restores the `.mbz` built by the window in the local Moodle (5.1). The university's Moodle is a later step, not part of the pilot | Done 2026-12-21 in the local Moodle 5.1: `moodle/build.sh` builds the course (max grade 15 as expected), imports the bank (one category per unit) and creates one ungraded practice quiz per module with its questions; the `.mbz` contains the quiz and the 13 questions. Restoring the `.mbz` works in the local Moodle 5.1 (2026-12-22): the Rust-built `.mbz` of the example restores with the same rows as this build (`docs/RUST-STATUS.md`). The university import is not tried |
| 2 | A student can take the quiz and Moodle grades it as intended | Answer question 3 of the example with "12 horas": marked correct. Answer a question without `accept`: appears as essay to grade | Done 2026-12-21 in question preview: "12 horas" and "Quince días" marked correct, "8 horas" incorrect; the other 11 questions are essays. A student attempt in the generated quiz shows marks and correctness only: no right answer and no sources after the attempt |
| 3 | The teacher corrects a batch of questions and the result is a loaded course | She reads the audit report (or a printout of it) and tells Valentín approve or reject for every question | Possible today with `report`; check that she can follow it |
| 4 | Teacher work is small | Minutes the teacher spends per question and number of times she needs help; target set after the first run | Not measured |
| 5 | Every question is traceable | `validate` shows 0 errors and the report lists origin, quote and approver for every question | Done in code |
| 6 | The assessment resists AI | See below | Not measured |

## Gaps that block the pilot
1. **Where the drafts come from.** The tool calls no AI. Valentín drafts the questions (with an assistant if he wants) and puts them in `proposals/`.
2. **A real course.** The example has 15 points and 13 questions about a fictional company. The pilot needs her real course with a total of 100 points and the sources she uses.
3. **Local Moodle check.** Done for the example (see criteria 1 and 2). Repeat it with her real course.
4. **Readable for the teacher.** Check that the audit report shows the cited passage clearly enough for her to correct a question. Today it shows only the fragment, not the full article.

Later, outside the pilot: ask the university IT service whether the university role can import questions. It matters only when the course goes to the university's Moodle.

## Protection against students using AI
Be clear about the limit: **a quiz that students take at home cannot be made AI-proof.** The tool can only avoid making it easy.

The risk comes from the design itself. Every question must be quotable from a source, so the cheapest question to write ("how many days do I get if I marry?") is the one a student answers by pasting the sources into an assistant. The better kinds in the example are the ones that need judgment: `limit`, `source_hierarchy`, `ambiguous`, `deprecated`.

Proposed measures, in order of cost:
1. **Test each question against an assistant** (manual, outside the tool): give an assistant the sources and the prompt. If it answers correctly, mark the question `AI-answerable` and keep it only as practice, not as graded work. Record the result in the report.
2. **Weight the grade towards what an assistant cannot hand in**: the M6 rubric (project and process evidence) and questions about the student's own case, not the sources.
3. **Moodle settings**: random question order, time limit, one attempt, a larger bank than each quiz draws. These come from Moodle, not from this tool, and only slow a student down.
4. **Proctored or in-person assessment** for what must count. This is a course decision, not a tool feature.

Nothing from 1 to 3 is implemented. Measure 1 would need a new field in the spec (for example `ai_check = "answered"` or `"resisted"`) and a line in the report.

## Open decisions for Valentín
- Who drafts the questions for the pilot, and from which material?
- Does the pilot grade with auto-correct (`accept`) or does the teacher grade essays by hand? The second contradicts "minimum teacher work".
