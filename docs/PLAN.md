# moodle-craft: implementation plan

> **Historical.** This is the plan of the Python tool, retired in plan 4 task 7 (it stays in git history). Current plans: `docs/superpowers/plans/`.

> **For whoever executes this plan** (another session, without the original conversation's context): use `superpowers:subagent-driven-development` (recommended) or `superpowers:executing-plans`. Steps have `- [ ]` checkboxes. Work in the **`moodle-craft` repository**, not in the course repository. Talk to the author (Valentín) in Spanish in chat; everything written to the repository is in English, except the exceptions listed under *Global constraints*.

**Goal:** a command-line tool that, from a course data file, validates consistency (points, learning outcomes, sources), generates the question bank in Moodle XML, the course structure in Moodle, and an audit report that traces every question and criterion back to its origin.

**Architecture:** Python package `moodle_craft` with an immutable data model (`spec.py`), pure validators that return lists of `Issue`, generators that produce text or files, and a thin CLI. The tool calls no AI: proposals are stored as files and approved with a command.

**Stack:** Python 3.12, standard library only (`tomllib`, `dataclasses`, `xml.etree`, `unittest`, `argparse`). Docker only for the manual test against Moodle. **No pytest** (not installed on the author's machine): `python3 -m unittest discover -s tests -v`.

**Reference design:** `docs/DESIGN.md` (in this repository).

## Source material to copy (read-only)
Everything is fictional and may be copied. `ORIGIN=<course-repo>/.claude/worktrees/reverent-benz-8d992d`:
- `ORIGIN/material/estudio-atlantica/` (corpus documents and `preguntas.csv`, 13 questions; `test_corpus.py` holds the verification logic to port).
- `ORIGIN/tools/moodle/` (Moodle course-structure generator; branch `tools-moodle`, PR pending; **pin commit `3f20d77`**. The plan's branch only has `tools/moodle/build/`, so copy from there: `git show 3f20d77:tools/moodle/<file>`; files: `build_course.php`, `spec_from_curso.py`, `docker-compose.yml`, `up.sh`, `build.sh`, `README.md`).
- `ORIGIN/curso/horas.toml` and `ORIGIN/tools/check_horas.py` (points and hours logic).

## Who it is for
The tool is **for teachers**, not for its author. The first person to pilot it is **the teacher** (Valentín decides; the teacher validates). Consequences: the main path (`validate`, `report`, `bank`) must not require knowing git or Docker; error messages and the report are in Spanish, clear, and name the affected line or question; the documentation (task 10) is tested with the teacher, not with whoever wrote it. Docker is only for the local Moodle test (task 9).

## Global constraints
- **All names in English, no exceptions:** repository, package, modules, classes, functions, TOML keys, enum values (`kind`, `status`), CLI commands, folders, example files and test names. Never Spanish names.
- **Language of text:** code, comments, documentation, READMEs and commit messages are in English. **Only text a teacher reads at run time is Spanish:** error and warning messages, the audit report, and the course content itself (question prompts, expected answers, criterion names).
- Python 3.12 standard library only. Zero third-party dependencies.
- No personal data, password, token or API key in the repository. Example data is fictional.
- The tool **makes no network calls and no calls to AI services**.
- Tests named `test_shouldXWhenY` (for example `test_shouldReportP001WhenModulePointsDoNotSumToTotal`). Mock only at architectural boundaries (filesystem and network), never between internal layers.
- A check has the format `source#article#fragment`. The article key is the number as it appears after `Art.`, without spaces: `12`, or `12a` if a document had a lettered article. Note: `art. 12 a` in an expected answer means *paragraph a) of article 12*, not a different article; the current corpus only has numeric articles.
- A question whose answer cites a `deprecated` source is valid only if its kind is `deprecated` (deliberate trap).
- Stable issue codes: `P001`, `P002`, `T001`..`T003`, `V001`..`V006`.

## Review Focus
Inputs the design implies but no task names, with the expected behaviour (each line has its test in the task shown):
1. **Fragment with Markdown formatting** (`**bold**`, line breaks, double spaces, composed accents): comparison ignores bold, normalizes whitespace and Unicode (NFC). → Task 3.
2. **Lettered articles** (`Art. 12a`) or non-consecutive numbering: they do not break the parser; a missing article yields `V002`, never an exception. → Task 3.
3. **XML characters** (`<`, `&`, quotes, `¿`) in prompts and answers: the XML stays valid. → Task 4.
4. **Dangling references:** a question with a unit, criterion or source that does not exist, duplicate ids or an empty spec: `SpecError` with a clear message, not a Python traceback. → Tasks 1, 2 and 3.
5. **Decimal points** (1.25 + 1.25 + 1.0 + 1.0 + 0.5): sums are compared with tolerance 0.01, not exact equality (use one named constant). → Task 2.

---

### Task 0: Repository and scaffolding — DONE (`a76c97f`, `35f423a`)
**Files:** Create `README.md`, `.gitignore`, `docs/DESIGN.md` (copy of the design), `moodle_craft/__init__.py`, `tests/__init__.py`, `tests/test_smoke.py`.
**Interfaces:** Produces: importable package `moodle_craft`; tests with `python3 -m unittest discover -s tests -v`.
- [x] `git init` in a new folder outside the course repository called `moodle-craft` (**do not create the GitHub repository; Valentín does**).
- [x] Write `test_shouldImportPackageWhenTestsRun` (`import moodle_craft`), create the package, run it: passes.
- [x] `README.md`: what it is, how to run the tests, link to `docs/DESIGN.md`. `.gitignore`: `__pycache__/`, `build/`, `.env`.
- [x] Commit: `chore: scaffold repository`.

### Task 1: Data model and spec loading — DONE
**Files:** Create `moodle_craft/spec.py`, `tests/test_spec.py`, `tests/fixtures/mini/course.toml`, `tests/fixtures/mini/sources/{convention-2026.md,convention-2024.md}`.
**Interfaces:** Produces:
```python
@dataclass(frozen=True) class Source: id: str; file: str; version: str; status: str  # "current" | "deprecated"
@dataclass(frozen=True) class Check: source: str; article: str; fragment: str
@dataclass(frozen=True) class Question: n: int; prompt: str; kind: str; answer: str; unit: str; criterion: str; checks: tuple[Check, ...]; origin: str  # "author" | "proposal:<id>"
@dataclass(frozen=True) class Criterion: name: str; points: float
@dataclass(frozen=True) class Rubric: id: str; name: str; module: str; criteria: tuple[Criterion, ...]
@dataclass(frozen=True) class Unit: id: str; title: str; outcomes: tuple[str, ...]; evidence_for: tuple[str, ...]  # names of the criteria this unit provides evidence for
@dataclass(frozen=True) class Module: id: str; name: str; hours: int; points: float; units: tuple[Unit, ...]; exercise_points: float = 0  # part of `points` that is not the rubric
@dataclass(frozen=True) class Spec: name: str; total_points: float; outcomes: tuple[str, ...]; sources: tuple[Source, ...]; modules: tuple[Module, ...]; rubrics: tuple[Rubric, ...]; questions: tuple[Question, ...]; base: Path
class SpecError(Exception): ...
def load_spec(path: Path) -> Spec
```
- [x] Create `tests/fixtures/mini/course.toml`: a 100-point course, 2 modules (60 and 40), 2 outcomes (`LO1`, `LO2`), 2 sources (`convention-2026` current, `convention-2024` deprecated), 1 rubric of 5 criteria summing to 60, and 3 questions (normal, `deprecated`, `absent`). Sources are Markdown with 3 articles in the format `**Art. N. Title.** text`. Checks go in the TOML as the string `"source#article#fragment"`.
- [x] Tests: `test_shouldLoadSpecWhenFileIsValid` (3 questions, 2 sources, `total_points == 100`); `test_shouldRaiseSpecErrorWhenKeyIsMissing`; `test_shouldRaiseSpecErrorWhenQuestionIdsAreDuplicated`; `test_shouldRaiseSpecErrorWhenFileIsEmpty`. Run: they fail.
- [x] Implement `load_spec` with `tomllib` (`split("#", 2)` for checks). Run: they pass. Commit `feat: spec model and loader`.
  Extra tests beyond the plan: malformed TOML, wrong `check` format, missing file, `#` inside a fragment. Messages are in Spanish.

### Task 2: Points and traceability validation — DONE
**Files:** Create `moodle_craft/validate.py`, `tests/test_validate.py`.
**Interfaces:** Consumes: `Spec`. Produces:
```python
@dataclass(frozen=True) class Issue: level: str; code: str; message: str; ref: str  # level "error" | "warning"
def validate_points(spec: Spec) -> list[Issue]        # P001, P002
def validate_traceability(spec: Spec) -> list[Issue]  # T001, T002, T003
```
- [x] Tests with the mini spec and variants built with `dataclasses.replace`: `test_shouldReportP001WhenModulePointsDoNotSumToTotal` (99 vs 100); `test_shouldReportP002WhenRubricDoesNotSumToModulePoints`; `test_shouldAcceptDecimalsWhenDifferenceIsBelowTolerance`; `test_shouldReportT001WhenOutcomeHasNoUnit`; `test_shouldReportT002WhenRubricCriterionHasNoEvidence`; `test_shouldReportT003WhenQuestionReferencesMissingUnitOrCriterion`.
- [x] Run: they fail. Implement. Run: they pass. Commit `feat: points and traceability validation`.
  Extra test: `test_shouldReportP002WhenRubricModuleDoesNotExist`. The tolerance is the constant `POINTS_TOLERANCE`.
  **Resolved:** `Module` has an optional `exercise_points` (default 0, TOML key of the same name). `P002` requires the rubric to sum `points - exercise_points`. Task 8 sets `exercise_points = 6` for M3 (15 points: 6 exercises + 9 rubric).

### Task 3: Verifying questions against sources — DONE
**Files:** Create `moodle_craft/sources.py`, `tests/test_sources.py`.
**Interfaces:** Consumes: `Spec`, `Issue`. Produces:
```python
def load_articles(path: Path) -> dict[str, str]           # "12" -> text; key = number after "Art." without spaces ("12", "12a")
def normalize(text: str) -> str                           # strips ** and _, normalizes whitespace and Unicode NFC, lowercases
def verify_questions(spec: Spec) -> list[Issue]           # V001..V006
def coverage(spec: Spec) -> dict[str, list[str]]          # source id -> articles that no question cites
```
- [x] Tests (mini spec): `test_shouldPassWhenFragmentIsInArticle`; `test_shouldReportV001WhenSourceDoesNotExist`; `test_shouldReportV002WhenArticleDoesNotExistWithoutRaising`; `test_shouldReportV003WhenFragmentIsNotFound`; `test_shouldIgnoreBoldAndLineBreaksWhenComparing`; `test_shouldMatchComposedAndPrecomposedAccents`; `test_shouldReportV004WhenQuestionHasNoChecks`; `test_shouldReportV005WhenAbsentQuestionAppearsInAnySource` (source `ABSENT`; the fragment is searched **literally**, not as a regex, case-insensitively, through `normalize`, in every article of every source; the original `test_corpus.py` used a regex only here, and that difference must not be copied); `test_shouldReportV006WhenNormalQuestionCitesDeprecatedSource`; `test_shouldAcceptDeprecatedSourceWhenQuestionKindIsDeprecated`; `test_shouldListArticlesWithoutQuestionsInCoverage`.
- [x] Run: they fail. Implement (original regex: `\*\*Art\. (\d+[a-z]?)\.[^*]*\*\*(.*?)(?=\n\n\*\*Art\.|\Z)` with `re.S`; see `ORIGIN/material/estudio-atlantica/test_corpus.py`). Run: they pass. Commit `feat: question verification against sources`.

### Task 4: Question bank in Moodle XML — DONE (manual import check pending)
**Files:** Create `moodle_craft/moodle_xml.py`, `tests/test_moodle_xml.py`.
**Interfaces:** Consumes: `Question`. Produces: `def to_moodle_xml(questions: Sequence[Question], root_category: str) -> str`.
- [ ] Tests: `test_shouldProduceWellFormedXmlWhenTextHasSpecialCharacters` (prompt with `¿<&>"`, parsed with `xml.etree.ElementTree.fromstring`); `test_shouldCreateOneCategoryPerUnit`; `test_shouldCreateOneShortAnswerPerQuestion`; `test_shouldIncludeSourceInFeedback` (the student sees the origin citation).
- [ ] Implement with `xml.etree` (type `shortanswer`, `<answer fraction="100">` with the expected answer). Run: they pass. Commit `feat: Moodle XML question bank`.
- [ ] **Manual check (Valentín):** import the XML into the local Moodle 5.1 (Question bank → Import → Moodle XML) and record the result in the README. Do it before tasks 5–10: it is the only proof the XML is usable.

### Task 5: Audit report — DONE (Question gained optional approved_by and approval_date)
**Files:** Create `moodle_craft/report.py`, `tests/test_report.py`.
**Interfaces:** Consumes: `Spec`, `list[Issue]`, coverage. Produces: `def audit_report(spec: Spec, issues: Sequence[Issue], cov: dict[str, list[str]]) -> str` (Markdown, in Spanish).
- [ ] Tests: `test_shouldListEachQuestionWithOriginAndChecks`; `test_shouldShowProposerAndApproverWhenQuestionComesFromProposal`; `test_shouldShowErrorsFirstAndSummaryLast`; `test_shouldListArticlesWithoutCoverage`.
- [ ] Implement. Commit `feat: audit report`.

### Task 6: AI proposals and approval — DONE
**Files:** Create `moodle_craft/proposals.py`, `tests/test_proposals.py`.
**Interfaces:** Consumes: `Spec`, `verify_questions`. Produces:
```python
@dataclass(frozen=True) class Proposal: id: str; question: Question; model: str; date: str; input: str; status: str  # "proposed" | "approved" | "rejected"
def load_proposal(path: Path) -> Proposal
def approve(spec_path: Path, proposal_path: Path, approver: str, date: str) -> None
```
- [ ] A proposal is a TOML file with the fields of `Proposal`. `approve` adds the question to the spec only if **all its checks pass**; otherwise it raises `SpecError` with the failing code and modifies nothing. The added question stores `origin = "proposal:<id>"`, `approved_by` and `approval_date`.
- [ ] Tests: `test_shouldAddQuestionWhenChecksPass`; `test_shouldRejectAndLeaveSpecUntouchedWhenCheckFails`; `test_shouldRecordApproverAndDate`; `test_shouldNotApproveSameProposalTwice`.
- [ ] Commit `feat: proposals and approval`.

### Task 7: Command line — DONE
**Files:** Create `moodle_craft/__main__.py`, `moodle_craft/cli.py`, `tests/test_cli.py`.
**Interfaces:** Produces: `python3 -m moodle_craft validate|bank|report|approve|new-question <args>`; `def main(argv: Sequence[str] | None = None) -> int` (0 no errors, 1 errors, 2 incorrect usage).
- [ ] Tests with the mini spec: `test_validateShouldReturn0WhenAllChecksPass`; `test_validateShouldReturn1AndListCodesWhenThereAreErrors`; `test_bankShouldWriteXmlToGivenPath`; `test_reportShouldWriteMarkdown`; `test_approveShouldReturn1WhenCheckFails`; `test_newQuestionShouldWriteProposalTemplateThatLoadProposalCanRead` (`new-question <course.toml> --id <id> --out <folder>` writes a proposal TOML with every field of `Proposal` present and Spanish placeholder text, with the next free question number and the unit and criterion names of the spec listed in comments, so a teacher never starts from a blank file); `test_newQuestionShouldReturn1WhenIdAlreadyExists`.
- [ ] Implement with `argparse`. Commit `feat: CLI`.

### Task 8: Example course (the first stretch of the real course) — DONE (module 3 only, total 15; see examples/atlantica-studio/course.toml header)
**Files:** Create `examples/atlantica-studio/course.toml`, `examples/atlantica-studio/sources/*.md`, `tests/test_example_atlantica_studio.py`, `tools/convert_questions_csv.py`.
**Interfaces:** Consumes: `ORIGIN/material/estudio-atlantica/preguntas.csv` and its four documents.
- [ ] `tools/convert_questions_csv.py`: converts `preguntas.csv` (columns `n,pregunta,tipo,respuesta_esperada,unidad,criterio_rubrica,verificaciones`) into the TOML `[[questions]]`. Checks `doc#art#pattern` pass through unchanged; the CSV source ids are `politica`, `convenio-2026`, `convenio-2024`, `acuerdo`, `AUSENTE`, mapped to `policy`, `convention-2026`, `convention-2024`, `agreement` and `ABSENT`. The kinds `normal`, `ausente`, `derogada`, `ambigua`, `dos fragmentos`, `límite` and `jerarquía de fuentes` map to `normal`, `absent`, `deprecated`, `ambiguous`, `two_fragments`, `limit` and `source_hierarchy`.
- [ ] **Single source of points: `ORIGIN/curso/horas.toml`** (M1 6, M2 9, M3 15, M4 20, M5 15; they sum to 65 in `[puntos]`; the 35 points of M6 are in `[m6.rubrica.proyecto|memoria|defensa]` (20 + 5 + 10, summing the criteria) and `tools/check_horas.py` already checks 65 + 35 = 100). If the task-8 example only includes M3, the 100-point test of task 9 must use a complete TOML (for example `horas.toml` converted) and not the example. Do not use the points in `docs/MOODLE-LOCAL-PRUEBAS.md` of the course repository: they come from a test environment and are inconsistent with each other (M3 rubric of 20 and of 15; categories 15/15/20/15/25/10).
- [ ] Complete module 3 (15 points: exercises 6 + rubric 9, five criteria: *Colección y preparación*, *Búsqueda y uso*, *Citas y fuentes*, *Informe y verificación*, *Mantenimiento y limitaciones*; criterion names stay as they are, in Spanish, because they are course content; if a Spanish title is needed alongside an identifier, use an English slug such as `collection-and-preparation`). Source: `ORIGIN/curso/modulo-03/TRAZABILIDAD.md` and `ORIGIN/curso/horas.toml`. If the points per criterion are not in the documents, use 1.8 (9 / 5) and mark it in a comment as a provisional value.
- [ ] Test: `test_shouldValidateWithoutErrorsWhenLoadingAtlanticaStudioExample` (the 13 questions pass their checks; those of kind `deprecated` and `absent` are expected as traps). Adjust data until it passes. Commit `feat: Atlantica Studio example course`.

### Task 9: Moodle course-structure generator — Python DONE; manual Moodle check pending (Valentín). JSON keys of build_course.php renamed to English, activity intro (minutes) dropped, `moodle-spec` CLI command added
**Files:** Create `moodle_craft/moodle_course.py`, `moodle/build_course.php` (ported), `moodle/docker-compose.yml`, `moodle/up.sh`, `moodle/build.sh`, `tests/test_moodle_course.py`.
**Interfaces:** Consumes: `Spec`. Produces: `def moodle_specification(spec: Spec) -> dict` (the JSON that `build_course.php` reads: sections, activities, deliverables with rubric, exercises and points).
- [ ] Port `ORIGIN/tools/moodle/spec_from_curso.py` so that it starts from `Spec` instead of reading `horas.toml` and the dossiers. Tests: `test_shouldSumTo100PointsInMoodleSpecification`; `test_shouldCreateOneSectionPerModule`; `test_shouldCreateOneRubricPerDeliverableWithSpecPoints`. Points come from `horas.toml` (see task 8), with the course using the "Natural" grade aggregation and no extra-credit flag on categories.
- [ ] Copy `build_course.php`, `docker-compose.yml` and `up.sh` from `ORIGIN/tools/moodle/` (commit `3f20d77`) with no behaviour change (already tested). `moodle/build.sh` generates `build/course.json` with `moodle_specification` and runs the PHP.
- [ ] **Manual check (Valentín):** `moodle/up.sh` and `moodle/build.sh` against the local Moodle: the course maximum grade must come out as 100. Commit `feat: Moodle course structure from spec`.

### Task 10: Document the format for other authors — DONE (the teacher's pilot of WORKFLOW.md pending)
**Files:** Create `docs/SPEC-FORMAT.md`, `docs/WORKFLOW.md`; Modify `README.md`.
- [ ] `SPEC-FORMAT.md`: every TOML key with a minimal example copied from `tests/fixtures/mini/course.toml`. `WORKFLOW.md`: how a question is proposed, approved and validated step by step, and how to read the audit report. A teacher who has not seen this plan must be able to create her first question without asking. **the teacher runs that test**, following only `WORKFLOW.md`; whatever fails for her is fixed in the document or in the error message, not in a separate explanation.
- [ ] Test: `test_shouldLoadFormatExampleWhenCopiedFromDocument` extracts the TOML block from `SPEC-FORMAT.md` and loads it with `load_spec`. Commit `docs: spec format and workflow`.

## Self-review
- **Design coverage:** goals 1 and 2 (tasks 1–3, 5, 8, 9); 3 (task 6); 4 (global constraints); validations of section 5.3 (2–3); generators (4, 5, 9); proposals (6); first stretch (8); location (0).
- **Out of this plan:** other modules (M1, M2, M4, M5, M6), teaching materials, question types other than short answer, and connecting to the university's Moodle.
- **Pending for the teacher:** pilot `WORKFLOW.md` with a new question (task 10) and say which messages she did not understand.
- **Pending for Valentín:** import the XML into Moodle, the two manual checks, and confirm with the university IT service whether the university role allows importing questions.
