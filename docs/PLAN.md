# moodle-craft: plan de implementación

> **Para quien ejecute este plan** (otra sesión, sin el contexto de la conversación original): usa `superpowers:subagent-driven-development` (recomendado) o `superpowers:executing-plans`. Los pasos llevan casillas `- [ ]`. Trabaja en el **repositorio nuevo `moodle-craft`**, no en `course-repo`. Responde al autor en español.

**Objetivo:** una herramienta de línea de comandos que, a partir de un archivo de datos del curso, valida la coherencia (puntos, resultados de aprendizaje, fuentes), genera el banco de preguntas en Moodle XML, la estructura del curso en Moodle y un informe de auditoría que permite seguir cada pregunta y criterio hasta su origen.

**Arquitectura:** paquete Python `moodle_craft` con un modelo de datos inmutable (`spec.py`), validadores puros que devuelven listas de `Issue`, generadores que producen texto o archivos y una CLI fina. La herramienta no llama a ninguna IA: las propuestas se guardan como archivos y se aprueban con un comando.

**Stack:** Python 3.12, solo biblioteca estándar (`tomllib`, `dataclasses`, `xml.etree`, `unittest`, `argparse`). Docker solo para la prueba manual con Moodle. **Sin pytest** (no está instalado en la máquina del autor): `python3 -m unittest discover -s tests -v`.

**Diseño de referencia:** `docs/superpowers/specs/2026-12-21-compilador-de-curso-design.md` de `course-repo` (ruta local: `course-repo/.claude/worktrees/reverent-benz-8d992d/`, rama `diseno-compilador`). **Cópialo al repositorio nuevo como `docs/DESIGN.md` en la tarea 0** (está en español; no hace falta traducirlo).

## Material de origen que hay que copiar (solo lectura)
Todo es ficticio y se puede copiar. `ORIGEN=course-repo/.claude/worktrees/reverent-benz-8d992d`:
- `ORIGEN/material/estudio-atlantica/` (documentos del corpus y `preguntas.csv`, 13 preguntas; `test_corpus.py` tiene la lógica de verificación que hay que portar).
- `ORIGEN/tools/moodle/` (generador de la estructura de Moodle; rama `tools-moodle`, PR pendiente; **fija el commit `3f20d77`**. En la rama del plan solo existe `tools/moodle/build/`, así que copia desde ahí: `git show 3f20d77:tools/moodle/<archivo>`; archivos: `build_course.php`, `spec_from_curso.py`, `docker-compose.yml`, `up.sh`, `build.sh`, `README.md`).
- `ORIGEN/curso/horas.toml` y `ORIGEN/tools/check_horas.py` (lógica de puntos y horas).

## Para quién es
La herramienta es **para profesorado**, no para su autor. La primera persona que la pilota es **Ana** (decide Valentín; Ana valida). Consecuencias: el camino principal (`validate`, `report`, `bank`) no puede exigir saber git ni Docker; los mensajes de error y el informe van en español, claros y con la línea o pregunta afectada; la documentación (tarea 10) se prueba con Ana, no con quien la escribió. Docker queda solo para la prueba con Moodle local (tarea 9).

## Restricciones globales
- **Todos los nombres en inglés, sin excepción:** repositorio, paquete, módulos, clases, funciones, claves del TOML, valores de enumeraciones (`kind`, `status`), comandos de la CLI, carpetas, archivos de ejemplo y nombres de pruebas. Nunca nombres en español. Lo único en español es lo que lee una persona: mensajes, informe de auditoría, documentación y el contenido del curso (enunciados, nombres de criterios).
- Solo biblioteca estándar de Python 3.12. Cero dependencias de terceros.
- Ningún dato personal, contraseña, token o clave de API en el repositorio. Datos de ejemplo ficticios.
- La herramienta **no hace llamadas de red ni a servicios de IA**.
- Pruebas con nombres `test_shouldXWhenY` (por ejemplo `test_shouldReportP001WhenModulePointsDoNotSumToTotal`). Se mockea solo en los límites de la arquitectura (sistema de archivos y red), nunca entre capas internas.
- Una verificación (`check`) tiene el formato `source#article#fragment`. La clave del artículo es el número tal como aparece tras `Art.`, sin espacios: `12`, o `12a` si el documento tuviera un artículo con letra. Ojo: `art. 12 a` en una respuesta esperada significa *apartado a) del artículo 12*, no un artículo distinto; el corpus actual solo tiene artículos numéricos.
- Una pregunta cuya respuesta cite una fuente `deprecated` solo es válida si su tipo es `deprecated` (trampa deliberada).
- Códigos de aviso estables: `P001`, `P002`, `T001`..`T003`, `V001`..`V006`.

## Review Focus
Entradas que el diseño implica pero ninguna tarea nombra, con el comportamiento esperado (cada línea tiene su prueba en la tarea indicada):
1. **Fragmento con formato Markdown** (`**negrita**`, saltos de línea, dobles espacios, acentos compuestos): la comparación ignora negritas, normaliza espacios y Unicode (NFC). → Tarea 3.
2. **Artículos con letra** (`Art. 12a`) o numeración no consecutiva: no rompen el parser; el artículo inexistente da `V002`, nunca una excepción. → Tarea 3.
3. **Caracteres XML** (`<`, `&`, comillas, `¿`) en enunciados y respuestas: el XML sigue siendo válido. → Tarea 4.
4. **Referencias colgantes:** pregunta con unidad, criterio o fuente que no existen, ids duplicados o spec vacía: `SpecError` con mensaje claro, no traza de Python. → Tareas 1, 2 y 3.
5. **Puntos decimales** (1,25 + 1,25 + 1,0 + 1,0 + 0,5): las sumas se comparan con tolerancia 0,01, no con igualdad exacta. → Tarea 2.

---

### Tarea 0: Repositorio y andamiaje
**Files:** Create `README.md`, `.gitignore`, `docs/DESIGN.md` (copia del diseño), `moodle_craft/__init__.py`, `tests/__init__.py`, `tests/test_smoke.py`.
**Interfaces:** Produces: paquete importable `moodle_craft`; pruebas con `python3 -m unittest discover -s tests -v`.
- [ ] `git init` en una carpeta nueva fuera de `course-repo` llamada `moodle-craft` (**no crees el repositorio en GitHub; lo hace Valentín**).
- [ ] Escribe `test_shouldImportPackageWhenTestsRun` (`import moodle_craft`). Ejecútala: falla. Crea el paquete. Ejecútala: pasa.
- [ ] `README.md`: qué es, cómo ejecutar las pruebas, enlace a `docs/DESIGN.md`. `.gitignore`: `__pycache__/`, `build/`, `.env`.
- [ ] Commit: `chore: scaffold repository`.

### Tarea 1: Modelo de datos y carga de la spec
**Files:** Create `moodle_craft/spec.py`, `tests/test_spec.py`, `tests/fixtures/mini/course.toml`, `tests/fixtures/mini/sources/{convention-2026.md,convention-2024.md}`.
**Interfaces:** Produces:
```python
@dataclass(frozen=True) class Source: id: str; file: str; version: str; status: str  # "current" | "deprecated"
@dataclass(frozen=True) class Check: source: str; article: str; fragment: str
@dataclass(frozen=True) class Question: n: int; prompt: str; kind: str; answer: str; unit: str; criterion: str; checks: tuple[Check, ...]; origin: str  # "author" | "proposal:<id>"
@dataclass(frozen=True) class Criterion: name: str; points: float
@dataclass(frozen=True) class Rubric: id: str; name: str; module: str; criteria: tuple[Criterion, ...]
@dataclass(frozen=True) class Unit: id: str; title: str; outcomes: tuple[str, ...]; evidence_for: tuple[str, ...]  # nombres de criterios que esta unidad evidencia
@dataclass(frozen=True) class Module: id: str; name: str; hours: int; points: float; units: tuple[Unit, ...]
@dataclass(frozen=True) class Spec: name: str; total_points: float; outcomes: tuple[str, ...]; sources: tuple[Source, ...]; modules: tuple[Module, ...]; rubrics: tuple[Rubric, ...]; questions: tuple[Question, ...]; base: Path
class SpecError(Exception): ...
def load_spec(path: Path) -> Spec
```
- [ ] Crea `tests/fixtures/mini/course.toml`: curso de 100 puntos, 2 módulos (60 y 40), 2 resultados (`LO1`, `LO2`), 2 fuentes (`convention-2026` current, `convention-2024` deprecated), 1 rúbrica de 5 criterios que suma 60 y 3 preguntas (normal, `deprecated`, `absent`). Las fuentes son Markdown con 3 artículos con el formato `**Art. N. Título.** texto`. Las verificaciones van en el TOML como cadena `"source#article#fragment"`.
- [ ] Pruebas: `test_shouldLoadSpecWhenFileIsValid` (3 preguntas, 2 fuentes, `total_points == 100`); `test_shouldRaiseSpecErrorWhenKeyIsMissing`; `test_shouldRaiseSpecErrorWhenQuestionIdsAreDuplicated`; `test_shouldRaiseSpecErrorWhenFileIsEmpty`. Ejecuta: fallan.
- [ ] Implementa `load_spec` con `tomllib` (`split("#", 2)` para las verificaciones). Ejecuta: pasan. Commit `feat: spec model and loader`.

### Tarea 2: Validaciones de puntos y trazabilidad
**Files:** Create `moodle_craft/validate.py`, `tests/test_validate.py`.
**Interfaces:** Consumes: `Spec`. Produces:
```python
@dataclass(frozen=True) class Issue: level: str; code: str; message: str; ref: str  # level "error" | "warning"
def validate_points(spec: Spec) -> list[Issue]        # P001, P002
def validate_traceability(spec: Spec) -> list[Issue]  # T001, T002, T003
```
- [ ] Pruebas con la spec mini y variantes hechas con `dataclasses.replace`: `test_shouldReportP001WhenModulePointsDoNotSumToTotal` (99 frente a 100); `test_shouldReportP002WhenRubricDoesNotSumToModulePoints`; `test_shouldAcceptDecimalsWhenDifferenceIsBelowTolerance`; `test_shouldReportT001WhenOutcomeHasNoUnit`; `test_shouldReportT002WhenRubricCriterionHasNoEvidence`; `test_shouldReportT003WhenQuestionReferencesMissingUnitOrCriterion`.
- [ ] Ejecuta: fallan. Implementa. Ejecuta: pasan. Commit `feat: points and traceability validation`.

### Tarea 3: Verificación de preguntas contra las fuentes
**Files:** Create `moodle_craft/sources.py`, `tests/test_sources.py`.
**Interfaces:** Consumes: `Spec`, `Issue`. Produces:
```python
def load_articles(path: Path) -> dict[str, str]           # "12" -> texto; clave = número tras "Art." sin espacios ("12", "12a")
def normalize(text: str) -> str                           # quita ** y _, normaliza espacios y Unicode NFC, minúsculas
def verify_questions(spec: Spec) -> list[Issue]           # V001..V006
def coverage(spec: Spec) -> dict[str, list[str]]          # id de fuente -> artículos que ninguna pregunta cita
```
- [ ] Pruebas (spec mini): `test_shouldPassWhenFragmentIsInArticle`; `test_shouldReportV001WhenSourceDoesNotExist`; `test_shouldReportV002WhenArticleDoesNotExistWithoutRaising`; `test_shouldReportV003WhenFragmentIsNotFound`; `test_shouldIgnoreBoldAndLineBreaksWhenComparing`; `test_shouldMatchComposedAndPrecomposedAccents`; `test_shouldReportV004WhenQuestionHasNoChecks`; `test_shouldReportV005WhenAbsentQuestionAppearsInAnySource` (fuente `ABSENT`; el fragmento se busca **literal** —no como regex—, sin distinguir mayúsculas, con `normalize` y en todos los artículos de todas las fuentes; el original `test_corpus.py` usaba regex solo aquí, y no hay que copiar esa diferencia); `test_shouldReportV006WhenNormalQuestionCitesDeprecatedSource`; `test_shouldAcceptDeprecatedSourceWhenQuestionKindIsDeprecated`; `test_shouldListArticlesWithoutQuestionsInCoverage`.
- [ ] Ejecuta: fallan. Implementa (regex del original: `\*\*Art\. (\d+[a-z]?)\.[^*]*\*\*(.*?)(?=\n\n\*\*Art\.|\Z)` con `re.S`; mira `ORIGEN/material/estudio-atlantica/test_corpus.py`). Ejecuta: pasan. Commit `feat: question verification against sources`.

### Tarea 4: Banco de preguntas en Moodle XML
**Files:** Create `moodle_craft/moodle_xml.py`, `tests/test_moodle_xml.py`.
**Interfaces:** Consumes: `Question`. Produces: `def to_moodle_xml(questions: Sequence[Question], root_category: str) -> str`.
- [ ] Pruebas: `test_shouldProduceWellFormedXmlWhenTextHasSpecialCharacters` (enunciado con `¿<&>"`, se parsea con `xml.etree.ElementTree.fromstring`); `test_shouldCreateOneCategoryPerUnit`; `test_shouldCreateOneShortAnswerPerQuestion`; `test_shouldIncludeSourceInFeedback` (el estudiante ve la cita de origen).
- [ ] Implementa con `xml.etree` (tipo `shortanswer`, `<answer fraction="100">` con la respuesta esperada). Ejecuta: pasan. Commit `feat: Moodle XML question bank`.
- [ ] **Verificación manual (Valentín):** importar el XML en el Moodle local 5.1 (Banco de preguntas → Importar → Moodle XML) y anotar el resultado en el README.

### Tarea 5: Informe de auditoría
**Files:** Create `moodle_craft/report.py`, `tests/test_report.py`.
**Interfaces:** Consumes: `Spec`, `list[Issue]`, cobertura. Produces: `def audit_report(spec: Spec, issues: Sequence[Issue], cov: dict[str, list[str]]) -> str` (Markdown).
- [ ] Pruebas: `test_shouldListEachQuestionWithOriginAndChecks`; `test_shouldShowProposerAndApproverWhenQuestionComesFromProposal`; `test_shouldShowErrorsFirstAndSummaryLast`; `test_shouldListArticlesWithoutCoverage`.
- [ ] Implementa. Commit `feat: audit report`.

### Tarea 6: Propuestas de IA y aprobación
**Files:** Create `moodle_craft/proposals.py`, `tests/test_proposals.py`.
**Interfaces:** Consumes: `Spec`, `verify_questions`. Produces:
```python
@dataclass(frozen=True) class Proposal: id: str; question: Question; model: str; date: str; input: str; status: str  # "proposed" | "approved" | "rejected"
def load_proposal(path: Path) -> Proposal
def approve(spec_path: Path, proposal_path: Path, approver: str, date: str) -> None
```
- [ ] Una propuesta es un TOML con los campos de `Proposal`. `approve` solo añade la pregunta a la spec si **todas sus verificaciones pasan**; si no, lanza `SpecError` con el código del fallo y no modifica nada. La pregunta añadida guarda `origin = "proposal:<id>"`, `approved_by` y `approval_date`.
- [ ] Pruebas: `test_shouldAddQuestionWhenChecksPass`; `test_shouldRejectAndLeaveSpecUntouchedWhenCheckFails`; `test_shouldRecordApproverAndDate`; `test_shouldNotApproveSameProposalTwice`.
- [ ] Commit `feat: proposals and approval`.

### Tarea 7: Línea de comandos
**Files:** Create `moodle_craft/__main__.py`, `moodle_craft/cli.py`, `tests/test_cli.py`.
**Interfaces:** Produces: `python3 -m moodle_craft validate|bank|report|approve <args>`; `def main(argv: Sequence[str] | None = None) -> int` (0 sin errores, 1 con errores, 2 uso incorrecto).
- [ ] Pruebas con la spec mini: `test_validateShouldReturn0WhenAllChecksPass`; `test_validateShouldReturn1AndListCodesWhenThereAreErrors`; `test_bankShouldWriteXmlToGivenPath`; `test_reportShouldWriteMarkdown`; `test_approveShouldReturn1WhenCheckFails`.
- [ ] Implementa con `argparse`. Commit `feat: CLI`.

### Tarea 8: Curso de ejemplo (el primer tramo del curso real)
**Files:** Create `examples/atlantica-studio/course.toml`, `examples/atlantica-studio/sources/*.md`, `tests/test_example_atlantica_studio.py`, `tools/convert_questions_csv.py`.
**Interfaces:** Consumes: `ORIGEN/material/estudio-atlantica/preguntas.csv` y los cuatro documentos.
- [ ] `tools/convert_questions_csv.py`: convierte `preguntas.csv` (columnas `n,pregunta,tipo,respuesta_esperada,unidad,criterio_rubrica,verificaciones`) a `[[questions]]` del TOML. Las verificaciones `doc#art#patron` pasan tal cual; los ids de fuente del CSV son `politica`, `convenio-2026`, `convenio-2024`, `acuerdo`, `AUSENTE`, que se mapean a `policy`, `convention-2026`, `convention-2024`, `agreement` y `ABSENT`. Los tipos `normal`, `ausente`, `derogada`, `ambigua`, `dos fragmentos`, `límite` y `jerarquía de fuentes` se mapean a `normal`, `absent`, `deprecated`, `ambiguous`, `two_fragments`, `limit` y `source_hierarchy`.
- [ ] **Fuente única de puntos: `ORIGEN/curso/horas.toml`** (M1 6, M2 9, M3 15, M4 20, M5 15; suman 65 en `[puntos]`; los 35 de M6 están en `[m6.rubrica.proyecto|memoria|defensa]` (20 + 5 + 10, suma de los criterios) y `tools/check_horas.py` ya comprueba 65 + 35 = 100. Si el ejemplo de la tarea 8 solo incluye M3, la prueba de 100 puntos de la tarea 9 debe usar un TOML completo —por ejemplo el de `horas.toml` convertido— y no el ejemplo). No uses los puntos de `docs/MOODLE-LOCAL-PRUEBAS.md`: son de un entorno de pruebas y son incoherentes entre sí (rúbrica de M3 de 20 y de 15; categorías 15/15/20/15/25/10). Completa el módulo 3 (15 puntos: ejercicios 6 + rúbrica 9, cinco criterios: *Colección y preparación*, *Búsqueda y uso*, *Citas y fuentes*, *Informe y verificación*, *Mantenimiento y limitaciones*; los nombres de los criterios se dejan tal cual porque son contenido del curso). Fuente: `ORIGEN/curso/modulo-03/TRAZABILIDAD.md` y `ORIGEN/curso/horas.toml`. Si los puntos de cada criterio no están en los documentos, usa 1,8 (9 / 5) y márcalo en un comentario como valor provisional.
- [ ] Prueba: `test_shouldValidateWithoutErrorsWhenLoadingAtlanticaStudioExample` (las 13 preguntas pasan las verificaciones; las de tipo `deprecated` y `absent` se esperan como trampas). Ajusta datos hasta que pase. Commit `feat: Atlantica Studio example course`.

### Tarea 9: Generador de la estructura de Moodle
**Files:** Create `moodle_craft/moodle_course.py`, `moodle/build_course.php` (portado), `moodle/docker-compose.yml`, `moodle/up.sh`, `moodle/build.sh`, `tests/test_moodle_course.py`.
**Interfaces:** Consumes: `Spec`. Produces: `def moodle_specification(spec: Spec) -> dict` (el JSON que lee `build_course.php`: secciones, actividades, entregables con rúbrica, ejercicios y puntos).
- [ ] Porta `ORIGEN/tools/moodle/spec_from_curso.py` para que parta de `Spec` en vez de leer `horas.toml` y los dosieres. Pruebas: `test_shouldSumTo100PointsInMoodleSpecification`; `test_shouldCreateOneSectionPerModule`; `test_shouldCreateOneRubricPerDeliverableWithSpecPoints`.
- [ ] Copia `build_course.php`, `docker-compose.yml` y `up.sh` de `ORIGEN/tools/moodle/` sin cambios de comportamiento (ya probados). `moodle/build.sh` genera `build/course.json` con `moodle_specification` y lanza el PHP.
- [ ] **Verificación manual (Valentín):** `moodle/up.sh` y `moodle/build.sh` sobre el Moodle local: la nota máxima del curso debe salir 100. Commit `feat: Moodle course structure from spec`.

### Tarea 10: Documentar el formato para otros autores
**Files:** Create `docs/SPEC-FORMAT.md`, `docs/WORKFLOW.md`; Modify `README.md`.
- [ ] `SPEC-FORMAT.md`: todas las claves del TOML con un ejemplo mínimo copiado de `tests/fixtures/mini/course.toml`. `WORKFLOW.md`: cómo se propone, aprueba y valida una pregunta paso a paso, y cómo leer el informe de auditoría. Una profesora que no ha visto este plan debe poder crear su primera pregunta sin preguntar. **Ana hace esa prueba** siguiendo solo `WORKFLOW.md`; lo que le falle se corrige en el documento o en el mensaje de error, no en una explicación aparte.
- [ ] Prueba: `test_shouldLoadFormatExampleWhenCopiedFromDocument` extrae el bloque TOML de `SPEC-FORMAT.md` y lo carga con `load_spec`. Commit `docs: spec format and workflow`.

## Autorrevisión
- **Cobertura del diseño:** objetivos 1 y 2 (tareas 1–3, 5, 8, 9); 3 (tarea 6); 4 (restricciones globales); validaciones del apartado 5.3 (2–3); generadores (4, 5, 9); propuestas (6); primer tramo (8); ubicación (0).
- **Fuera de este plan:** otros módulos (M1, M2, M4, M5, M6), los materiales didácticos, tipos de pregunta distintos de respuesta corta y la conexión con el Moodle de la university.
- **Pendiente para Ana:** pilotar `WORKFLOW.md` con una pregunta nueva (tarea 10) y decir qué mensajes no entendió.
- **Pendiente para Valentín:** crear el repositorio `moodle-craft` en GitHub, importar el XML en Moodle, las dos verificaciones manuales, y confirmar con el university IT service si su rol permite importar preguntas.
