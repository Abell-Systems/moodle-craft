"""Pure validators: they take a Spec and return Issues. Messages are in Spanish."""
from __future__ import annotations

from dataclasses import dataclass

from moodle_craft.spec import Spec

POINTS_TOLERANCE = 0.01


@dataclass(frozen=True)
class Issue:
    level: str  # "error" | "warning"
    code: str
    message: str
    ref: str


def _differs(a: float, b: float) -> bool:
    return abs(a - b) >= POINTS_TOLERANCE


def validate_points(spec: Spec) -> list[Issue]:
    issues: list[Issue] = []

    modules_total = sum(m.points for m in spec.modules)
    if _differs(modules_total, spec.total_points):
        issues.append(Issue(
            "error", "P001",
            f"Los módulos suman {modules_total:g} puntos y el curso declara {spec.total_points:g}.",
            "course",
        ))

    # The rubric covers the module points that are not exercises.
    module_points = {m.id: m.points - m.exercise_points for m in spec.modules}
    for rubric in spec.rubrics:
        ref = f"rubric:{rubric.id}"
        if rubric.module not in module_points:
            issues.append(Issue(
                "error", "P002",
                f"La rúbrica «{rubric.name}» apunta al módulo «{rubric.module}», que no existe.",
                ref,
            ))
            continue
        total = sum(c.points for c in rubric.criteria)
        if _differs(total, module_points[rubric.module]):
            issues.append(Issue(
                "error", "P002",
                f"La rúbrica «{rubric.name}» suma {total:g} puntos y el módulo «{rubric.module}» le asigna "
                f"{module_points[rubric.module]:g} (puntos del módulo menos ejercicios).",
                ref,
            ))
    return issues


def validate_traceability(spec: Spec) -> list[Issue]:
    issues: list[Issue] = []
    units = [u for m in spec.modules for u in m.units]

    covered = {outcome for u in units for outcome in u.outcomes}
    for outcome in spec.outcomes:
        if outcome not in covered:
            issues.append(Issue(
                "error", "T001",
                f"El resultado de aprendizaje «{outcome}» no tiene ninguna unidad.",
                f"outcome:{outcome}",
            ))

    evidenced = {name for u in units for name in u.evidence_for}
    for rubric in spec.rubrics:
        for criterion in rubric.criteria:
            if criterion.name not in evidenced:
                issues.append(Issue(
                    "error", "T002",
                    f"El criterio «{criterion.name}» de la rúbrica «{rubric.name}» no tiene evidencia en ninguna unidad.",
                    f"rubric:{rubric.id}",
                ))

    names = [c.name for r in spec.rubrics for c in r.criteria]
    for name in dict.fromkeys(n for n in names if names.count(n) > 1):
        issues.append(Issue(
            "error", "T004",
            f"El criterio «{name}» aparece en más de una rúbrica; los criterios se identifican por nombre y deben ser únicos.",
            "course",
        ))

    unit_ids = {u.id for u in units}
    criterion_names = {c.name for r in spec.rubrics for c in r.criteria}
    for question in spec.questions:
        ref = f"question:{question.n}"
        if question.unit not in unit_ids:
            issues.append(Issue(
                "error", "T003",
                f"La pregunta {question.n} apunta a la unidad «{question.unit}», que no existe.", ref,
            ))
        if question.criterion not in criterion_names:
            issues.append(Issue(
                "error", "T003",
                f"La pregunta {question.n} apunta al criterio «{question.criterion}», que no existe.", ref,
            ))
    return issues
