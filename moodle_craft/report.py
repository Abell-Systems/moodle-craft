"""Audit report in Markdown, in Spanish."""
from __future__ import annotations

import re
import unicodedata
from collections.abc import Sequence

from moodle_craft.calculated import datasets, evaluate
from moodle_craft.sources import ABSENT, ORIGINAL, label, load_sources
from moodle_craft.spec import Question, Spec
from moodle_craft.validate import Issue


def _highlight(article: str, fragment: str) -> str:
    """Bold the fragment in the article, matching it the way the check does (case, spaces, bold)."""
    words = unicodedata.normalize("NFC", fragment).replace("*", "").replace("_", "").split()
    if not words:
        return article
    pattern = r"[\s*_]+".join(re.escape(w) for w in words)
    return re.sub(pattern, lambda m: "**" + re.sub(r"[*_]", "", m.group(0)) + "**",
                  unicodedata.normalize("NFC", article), count=1, flags=re.I)


def _question(q: Question, sources: dict[str, dict[str, str]]) -> list[str]:
    origin = q.origin
    if q.approved_by:
        origin += f" (aprobada por {q.approved_by}, {q.approval_date})"
    lines = [f"### Pregunta {q.n} ({q.kind})", "", q.prompt, "", f"- Origen: {origin}"]
    if q.qtype == "multichoice":
        lines += [f"- Opciones: " + " · ".join(f"{'**' if i == q.correct else ''}{i}) {o}{'**' if i == q.correct else ''}"
                                              for i, o in enumerate(q.options, 1)) + "  (correcta en negrita)"]
    elif q.qtype == "truefalse":
        lines.append(f"- Correcta: {'verdadero' if q.correct else 'falso'}")
    elif q.qtype == "calculated":
        values = datasets(q.variables, q.decimals, 1, q.n)[0]
        lines += [f"- Fórmula: `{q.formula}`; variables: " + ", ".join(f"{n} entre {lo:g} y {hi:g}" for n, lo, hi in q.variables),
                  f"- Ejemplo con {', '.join(f'{k} = {v:g}' for k, v in values.items())}: {evaluate(q.formula, values):.4g}"
                  + (f" (tolerancia ±{q.tolerance:g} en términos relativos)" if q.tolerance else "")]
    elif q.qtype == "numerical":
        lines.append(f"- Valor correcto: {q.value:g}" + (f" (tolerancia ±{q.tolerance:g})" if q.tolerance else ""))
    if q.model:
        lines.append(f"- Redactada por: {q.model}, {q.proposed_on}. Entrada: {q.input}")
    lines.append(f"- Unidad: {q.unit} · Criterio: {q.criterion}")
    for c in q.checks:
        lines.append(f"- Cita (existe en la fuente; que respalde la respuesta lo juzga una persona): `{c.source}#{c.article}#{c.fragment}`")
        if c.source != ABSENT and c.article in sources.get(c.source, {}):
            lines += ["", f"  > {label(c.article).capitalize()} de {c.source}:"] + [f"  > {p}" for p in _highlight(sources[c.source][c.article], c.fragment).split("\n")]
    if not q.checks and q.kind == ORIGINAL:
        lines.append("- Fuente: ninguna (pregunta original del autor; la respuesta la revisa una persona, no una cita)")
    lines.append(f"- Respuesta esperada: {q.answer}")
    return lines + [""]


def audit_report(spec: Spec, issues: Sequence[Issue], cov: dict[str, list[str]]) -> str:
    ordered = sorted(issues, key=lambda i: i.level != "error")  # stable: errors first
    lines = [f"# Informe de auditoría: {spec.name}", "", "## Incidencias", ""]
    lines += [f"- **{i.level}** {i.code} ({i.ref}): {i.message}" for i in ordered] or ["Ninguna."]
    lines += ["", "## Preguntas", ""]
    sources = load_sources(spec)
    for q in spec.questions:
        lines += _question(q, sources)
    lines += ["## Apartados sin preguntas", ""]
    lines += [f"- {sid}: {', '.join(label(a) for a in arts)}" for sid, arts in cov.items() if arts] or ["Ninguno."]
    errors = sum(i.level == "error" for i in issues)
    unsourced = sum(1 for q in spec.questions if not q.checks)
    lines += ["", f"**Resumen:** {errors} error(es), {len(issues) - errors} aviso(s), {len(spec.questions)} pregunta(s)"
              + (f", {unsourced} sin fuente." if unsourced else ".")]
    return "\n".join(lines) + "\n"
