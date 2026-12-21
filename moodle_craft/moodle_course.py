"""JSON read by moodle/build_course.php: one section per module, one rubric per deliverable."""
from __future__ import annotations

from moodle_craft.spec import Module, Rubric, Spec


def _deliverable(name: str, criteria: list[dict]) -> dict:
    return {"name": name, "max": round(sum(c["points"] for c in criteria), 3), "criteria": criteria}


def _graded_items(module: Module, rubrics: list[Rubric]) -> list[dict]:
    if rubrics:
        return [_deliverable(f"Rúbrica {r.name}", [{"name": c.name, "points": c.points} for c in r.criteria])
                for r in rubrics]
    remaining = round(module.points - module.exercise_points, 3)
    # ponytail: a module without a rubric gets one single-criterion deliverable so the points still add up
    return [_deliverable(f"Entregable {module.name}", [{"name": "Entregable", "points": remaining}])] if remaining else []


def _section(module: Module, rubrics: list[Rubric]) -> dict:
    section = {
        "name": module.name,
        "category": module.name,
        "activities": [{"type": "page", "name": f"{u.id} {u.title}"} for u in module.units],
        "graded_items": _graded_items(module, [r for r in rubrics if r.module == module.id]),
    }
    if module.exercise_points:
        section["exercises"] = {"name": f"Ejercicios {module.name}", "max": module.exercise_points}
    return section


def moodle_specification(spec: Spec) -> dict:
    return {
        "name": spec.name,
        "short_name": "COURSE",
        "sections": [_section(m, list(spec.rubrics)) for m in spec.modules],
        "total_points": spec.total_points,
    }
