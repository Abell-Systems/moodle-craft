"""Immutable course model and loader for the TOML course spec."""
from __future__ import annotations

import tomllib
from dataclasses import dataclass
from pathlib import Path

from moodle_craft.calculated import datasets, evaluate, wildcards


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
    tolerance: float = 0  # numerical: accepted distance from `value`; calculated: accepted relative distance (0.01 = 1 %)
    formula: str = ""  # calculated: the right answer, e.g. "{price} * {units}"
    variables: tuple[tuple[str, float, float], ...] = ()  # calculated: (name, min, max)
    decimals: int = 1  # calculated: decimals of the variables
    items: int = 10  # calculated: how many sets of numbers Moodle can hand out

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


QUESTION_TYPES = ("essay", "shortanswer", "multichoice", "truefalse", "numerical", "calculated")


def _check_calculated(q: Question, where: str) -> None:
    if not q.formula or not q.variables:
        raise SpecError(f"{where.capitalize()} es calculada y necesita `formula` y `variables`.")
    names = [name for name, _, _ in q.variables]
    if any(lo > hi for _, lo, hi in q.variables):
        raise SpecError(f"En {where}, el mínimo de una variable no puede ser mayor que el máximo.")
    if not 0 <= q.decimals <= 6 or not 1 <= q.items <= 100:
        raise SpecError(f"En {where}, `decimals` va de 0 a 6 e `items` de 1 a 100.")
    used = wildcards(q.formula) | wildcards(q.prompt)
    if used - set(names):
        raise SpecError(f"En {where}, se usan {{{', '.join(sorted(used - set(names)))}}} sin declararlas en `variables`.")
    if set(names) - wildcards(q.prompt):
        raise SpecError(f"En {where}, el enunciado no usa todas las variables: faltan {{{', '.join(sorted(set(names) - wildcards(q.prompt)))}}}.")
    try:
        for values in datasets(q.variables, q.decimals, q.items, q.n):
            evaluate(q.formula, values)
    except ValueError as e:
        raise SpecError(f"En {where}, {e}.") from e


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
    if q.qtype == "calculated":
        _check_calculated(q, where)
    if q.tolerance < 0:
        raise SpecError(f"En {where}, `tolerance` no puede ser negativa.")
    return q


def _parse_variables(raw: dict, where: str) -> tuple[tuple[str, float, float], ...]:
    for name, bounds in raw.items():
        if (not isinstance(bounds, list) or len(bounds) != 2
                or not all(isinstance(b, (int, float)) and not isinstance(b, bool) for b in bounds)):
            raise SpecError(f"En {where}, la variable «{name}» debe escribirse como {name} = [mínimo, máximo].")
    return tuple((name, bounds[0], bounds[1]) for name, bounds in raw.items())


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
        formula=raw.get("formula", ""),
        variables=_parse_variables(raw.get("variables", {}), where),
        decimals=raw.get("decimals", 1),
        items=raw.get("items", 10),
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
