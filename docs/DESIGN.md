# Course compiler: design

> **Historical** (Python era). The product is now a Rust desktop app: `docs/superpowers/specs/2026-12-22-rust-desktop-design.md`.

> **Status:** construction started in a new repository (2026-12-21). Decisions that belong to the author are marked **decided**; the ones taken by Claude are marked **my decision**, so they can be corrected.

## 1. Intent
Automate the process of designing a course: structure, assessment system, tests and question bank. And make it **transparent**: anyone who validates the course (the teacher, the university, an external reviewer) can check where each element comes from and why, without having to take it on trust. Valentín uses it first for his courses; afterwards, other authors, who are teachers. **Decided.**

Why now: this course already has half of the system done by hand (`curso/horas.toml`, per-module traceability, 13 corpus questions checked against the text, a generator of the Moodle structure). What is missing is joining it into a single tool, extending it to tests and question bank, and leaving it in a format another author can use.

## 2. Goals, non-goals and anti-goals
**Goals**
1. One data file describes the course; from it come the Moodle structure, the rubrics, the question bank, the traceability tables and the checks.
2. **Every question and every assessment criterion can be traced back to its origin:** learning outcome, unit, and the exact fragment of the source document that supports the answer. A tool checks this and fails if it does not hold.
3. AI can propose drafts, but **nothing enters the course without the author's approval**, and each proposal records who made it, when, with what input and who approved it.
4. It works with tools already on the author's machine (standard Python, Docker for local Moodle). No paid services or accounts.

**Non-goals (for now)**
- Web interface, user accounts or hosting for other authors.
- Generating the full teaching content (videos, long texts). Structure, assessment and question bank first.
- Connecting to the university's Moodle with the current role (collaborating teacher without editing).

**Anti-goals** (even if it "works", it would be a failure)
- Questions or rubrics that sound good but cannot be traced to a source.
- A process that hides what the AI did and what the author did.
- Filler content generated in bulk without human review, which is exactly what this course sets out to avoid.

## 3. Constraints
- The current role in the university's Moodle does not allow editing and probably not importing questions or restoring backups (`docs/MOODLE-UNIVERSITY.md` in the course repository). The tool must generate files that someone with permissions can load.
- Fictional data in tests; no personal data or passwords in the repository.
- It must coexist with `curso/horas.toml` and `tools/check_horas.py` without breaking them.

## 4. Approaches considered
| Approach | What it is | Outcome |
|---|---|---|
| **A. Course compiler** | A data file defines the course; deterministic generators produce the files; AI only proposes drafts that can be approved | **Chosen by Valentín** |
| B. Conversational assistant | An agent generates everything and the author corrects | Discarded: weak traceability, contradicts transparency |
| C. Web application for other authors | Forms, accounts, hosting | Discarded for now: premature; reconsidered if other authors ask |

## 5. Design (approach A)
### 5.1 Flow
`course spec` → **validate** (consistency and source checks) → **generate** (Moodle, question bank, traceability, report) → **audit report** readable by the validator.
AI proposals enter through a separate folder and reach the spec only with the author's approval mark.

### 5.2 What the spec contains (my decision: TOML)
- **Learning outcomes** and their relation to modules.
- **Modules and units:** hours, points and assessment (already exists in `horas.toml`).
- **Sources:** documents with a version and a status (current, deprecated) and a short name to cite them. Example: `convention-2026`, `convention-2024` (deprecated, not a source).
- **Rubrics:** criteria, levels and points (as in M3 and M6).
- **Questions:** prompt, kind, expected answer, unit, rubric criterion and **checks**: a list of `source#article#literal fragment`, the format already used by `preguntas.csv`.

TOML because the project already uses it and it is read with Python's standard library, with no dependencies. If the spec grows, it is split into several files per module.

### 5.3 Validations ("transparency" made executable)
1. Hours and points add up to what they should (the current logic of `check_horas.py`).
2. Every learning outcome has at least one unit, one activity and one assessment criterion.
3. Every rubric criterion has evidence in some unit.
4. **Every question has checks and all of them hold:** the article exists and the fragment appears literally. A question whose answer cites a deprecated source is rejected or marked as a "deliberate trap".
5. Questions of kind "absent" check that the fragment is in no source.
6. Coverage: a report of which source articles have no question.

### 5.4 Generators
- **Question bank in Moodle XML format**, to import with editing permissions. *(My decision: XML because it keeps categories, feedback and several question types; GIFT is simpler but loses metadata.)*
- **Course structure and rubrics:** what `tools/moodle/` does today, now reading the new spec.
- **Traceability tables** per module (the equivalent of `TRAZABILIDAD.md`), generated, not hand-written.
- **Audit report:** one page listing each element, its origin, who proposed it, who approved it and which checks it passed.

### 5.5 AI proposals
A proposal is a file with: suggested content, the input used (for example, an article of the agreement), model and date, and status (`proposed`, `approved`, `rejected`). Only approved ones are incorporated. Approving implies the checks pass. **The tool calls no AI service by itself in this first version:** proposals are produced by the person or by an assistant such as Claude working with them, and are stored in the folder. *(My decision: avoids API keys and costs and keeps control.)*

## 6. First stretch (my decision)
**Question bank and assessment system of module 3**, because it already has a corpus, 13 verified questions and a five-criteria rubric. It includes:
1. Moving `preguntas.csv` into the spec with the schema of 5.2.
2. Validations 3 to 6, with tests.
3. The Moodle XML generator and the audit report.
4. Having `tools/moodle/build_course.php` read the spec.

It does not yet include M1, M2, M4, M5 and M6, nor the teaching materials.

## 7. Location (decided by Valentín)
**In a new, independent repository**, not in the course repository. This course will be its first example and first user. The repository is called `moodle-craft` (chosen by Valentín, 2026-12-21; all names in the code in English); the construction plan is in `docs/PLAN.md`.

## 8. What is left for whoever builds it
- Choose the final names of the format (fields and keys) while keeping compatibility with `horas.toml`.
- Question types besides short answer (multiple choice, true/false, matching) and their mapping to Moodle XML.
- How to mark "trap" questions (deprecated source, absent, ambiguous) so the test expects them.
- Test the XML import into the local Moodle 5.1.
- Document the format so another author can use it without asking.

## 9. Open questions
- Will the role Valentín has at the university allow importing questions? Confirm with the university IT service (`docs/MOODLE-UNIVERSITY.md` in the course repository). Meanwhile, the XML is tested locally.
