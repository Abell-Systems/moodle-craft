"""Immutable course model and loader for the TOML course spec."""
from __future__ import annotations

import tomllib
from dataclasses import dataclass
from pathlib import Path


class SpecError(Exception):
    """The spec cannot be loaded. The message is in Spanish: teachers read it."""


@dataclass(frozen=True)
class Source:
    id: str
    file: str
    version: str
    status: str  # "current" | "deprecated"


@dataclass(frozen=True)
class Check:
    source: str
    article: str
    fragment: str


@dataclass(frozen=True)
class Question:
    n: int
    prompt: str
    kind: str
    answer: str
    unit: str
    criterion: str
    checks: tuple[Check, ...]
    origin: str  # "author" | "proposal:<id>"
    approved_by: str = ""
    approval_date: str = ""
    model: str = ""  # who drafted it (copied from the proposal on approval)
    proposed_on: str = ""
    input: str = ""  # what the draft was made from
    accept: tuple[str, ...] = ()  # strings Moodle auto-grades as correct (`*` is a wildcard)
    type: str = ""  # essay | shortanswer | multichoice | truefalse | numerical; empty = shortanswer if `accept` else essay
    options: tuple[str, ...] = ()  # multichoice: the choices
    correct: int | bool | None = None  # multichoice: number (from 1) of the right option; truefalse: the right value
    value: float | None = None  # numerical: the right value
    tolerance: float = 0  # numerical: accepted distance from `value`

    @property
    def qtype(self) -> str:
        return self.type or ("shortanswer" if self.accept else "essay")


@dataclass(frozen=True)
class Criterion:
    name: str
    points: float


@dataclass(frozen=True)
class Rubric:
    id: str
    name: str
    module: str
    criteria: tuple[Criterion, ...]


@dataclass(frozen=True)
class Unit:
    id: str
    title: str
    outcomes: tuple[str, ...]
    evidence_for: tuple[str, ...]  # names of the criteria this unit provides evidence for


@dataclass(frozen=True)
class Module:
    id: str
    name: str
    hours: int
    points: float
    units: tuple[Unit, ...]
    exercise_points: float = 0  # part of `points` that is not the rubric (exercises, quizzes)


@dataclass(frozen=True)
class Spec:
    name: str
    total_points: float
    outcomes: tuple[str, ...]
    sources: tuple[Source, ...]
    modules: tuple[Module, ...]
    rubrics: tuple[Rubric, ...]
    questions: tuple[Question, ...]
    base: Path


def _require(table: dict, key: str, where: str):
    if key not in table:
        raise SpecError(f"Falta la clave «{key}» en {where}.")
    return table[key]


def _parse_check(raw: str, where: str) -> Check:
    parts = raw.split("#", 2)
    if len(parts) != 3:
        raise SpecError(
            f"La verificación «{raw}» de {where} no tiene el formato fuente#artículo#fragmento."
        )
    return Check(*parts)


QUESTION_TYPES = ("essay", "shortanswer", "multichoice", "truefalse", "numerical")


def _check_type(q: Question, where: str) -> Question:
    if q.type and q.type not in QUESTION_TYPES:
        raise SpecError(f"El tipo «{q.type}» de {where} no existe. Tipos: {', '.join(QUESTION_TYPES)}.")
    if q.qtype == "shortanswer" and not q.accept:
        raise SpecError(f"{where.capitalize()} es de respuesta corta y necesita `accept`.")
    if q.qtype == "multichoice":
        if len(q.options) < 2:
            raise SpecError(f"{where.capitalize()} es de opción múltiple y necesita al menos dos `options`.")
        if isinstance(q.correct, bool) or not isinstance(q.correct, int) or not 1 <= q.correct <= len(q.options):
            raise SpecError(f"En {where}, `correct` debe ser el número (desde 1) de la opción correcta, entre 1 y {len(q.options)}.")
    if q.qtype == "truefalse" and not isinstance(q.correct, bool):
        raise SpecError(f"En {where}, `correct` debe ser true o false.")
    if q.qtype == "numerical" and (isinstance(q.value, bool) or not isinstance(q.value, (int, float))):
        raise SpecError(f"{where.capitalize()} es numérica y necesita `value` (un número).")
    if q.tolerance < 0:
        raise SpecError(f"En {where}, `tolerance` no puede ser negativa.")
    return q


def _parse_question(raw: dict) -> Question:
    n = _require(raw, "n", "una pregunta")
    where = f"la pregunta {n}"
    return _check_type(Question(
        n=n,
        prompt=_require(raw, "prompt", where),
        kind=_require(raw, "kind", where),
        answer=_require(raw, "answer", where),
        unit=_require(raw, "unit", where),
        criterion=_require(raw, "criterion", where),
        checks=tuple(_parse_check(c, where) for c in raw.get("checks", [])),
        origin=raw.get("origin", "author"),
        approved_by=raw.get("approved_by", ""),
        approval_date=raw.get("approval_date", ""),
        model=raw.get("model", ""),
        proposed_on=raw.get("proposed_on", ""),
        input=raw.get("input", ""),
        accept=tuple(raw.get("accept", [])),
        type=raw.get("type", ""),
        options=tuple(raw.get("options", [])),
        correct=raw.get("correct"),
        value=raw.get("value"),
        tolerance=raw.get("tolerance", 0),
    ), where)


def _parse_unit(raw: dict) -> Unit:
    where = "una unidad"
    return Unit(
        id=_require(raw, "id", where),
        title=_require(raw, "title", where),
        outcomes=tuple(raw.get("outcomes", [])),
        evidence_for=tuple(raw.get("evidence_for", [])),
    )


def _parse_module(raw: dict) -> Module:
    where = "un módulo"
    return Module(
        id=_require(raw, "id", where),
        name=_require(raw, "name", where),
        hours=_require(raw, "hours", where),
        points=_require(raw, "points", where),
        units=tuple(_parse_unit(u) for u in raw.get("units", [])),
        exercise_points=raw.get("exercise_points", 0),
    )


def _parse_rubric(raw: dict) -> Rubric:
    where = "una rúbrica"
    return Rubric(
        id=_require(raw, "id", where),
        name=_require(raw, "name", where),
        module=_require(raw, "module", where),
        criteria=tuple(
            Criterion(_require(c, "name", where), _require(c, "points", where))
            for c in raw.get("criteria", [])
        ),
    )


def _parse_source(raw: dict) -> Source:
    where = "una fuente"
    return Source(
        id=_require(raw, "id", where),
        file=_require(raw, "file", where),
        version=_require(raw, "version", where),
        status=_require(raw, "status", where),
    )


def load_spec(path: Path) -> Spec:
    try:
        data = tomllib.loads(path.read_text(encoding="utf-8"))
    except OSError as error:
        raise SpecError(f"No se puede leer {path}: {error.strerror}.") from error
    except tomllib.TOMLDecodeError as error:
        raise SpecError(f"{path.name} no es un TOML válido: {error}.") from error

    questions = tuple(_parse_question(q) for q in data.get("questions", []))
    seen: set[int] = set()
    for question in questions:
        if question.n in seen:
            raise SpecError(f"La pregunta {question.n} está duplicada.")
        seen.add(question.n)

    return Spec(
        name=_require(data, "name", "el curso"),
        total_points=_require(data, "total_points", "el curso"),
        outcomes=tuple(data.get("outcomes", [])),
        sources=tuple(_parse_source(s) for s in data.get("sources", [])),
        modules=tuple(_parse_module(m) for m in data.get("modules", [])),
        rubrics=tuple(_parse_rubric(r) for r in data.get("rubrics", [])),
        questions=questions,
        base=path.parent,
    )
