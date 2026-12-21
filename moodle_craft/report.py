"""Audit report in Markdown, in Spanish."""
from __future__ import annotations

from collections.abc import Sequence

from moodle_craft.spec import Question, Spec
from moodle_craft.validate import Issue


def _question(q: Question) -> list[str]:
    origin = q.origin
    if q.approved_by:
        origin += f" (aprobada por {q.approved_by}, {q.approval_date})"
    lines = [f"### Pregunta {q.n} ({q.kind})", "", q.prompt, "", f"- Origen: {origin}"]
    if q.model:
        lines.append(f"- Redactada por: {q.model}, {q.proposed_on}. Entrada: {q.input}")
    lines.append(f"- Unidad: {q.unit} · Criterio: {q.criterion}")
    lines += [f"- Cita (existe en la fuente; que respalde la respuesta lo juzga una persona): `{c.source}#{c.article}#{c.fragment}`" for c in q.checks]
    return lines + [""]


def audit_report(spec: Spec, issues: Sequence[Issue], cov: dict[str, list[str]]) -> str:
    ordered = sorted(issues, key=lambda i: i.level != "error")  # stable: errors first
    lines = [f"# Informe de auditoría: {spec.name}", "", "## Incidencias", ""]
    lines += [f"- **{i.level}** {i.code} ({i.ref}): {i.message}" for i in ordered] or ["Ninguna."]
    lines += ["", "## Preguntas", ""]
    for q in spec.questions:
        lines += _question(q)
    lines += ["## Artículos sin preguntas", ""]
    lines += [f"- {sid}: {', '.join(arts)}" for sid, arts in cov.items() if arts] or ["Ninguno."]
    errors = sum(i.level == "error" for i in issues)
    lines += ["", f"**Resumen:** {errors} error(es), {len(issues) - errors} aviso(s), {len(spec.questions)} pregunta(s)."]
    return "\n".join(lines) + "\n"
