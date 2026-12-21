"""Command line: validate | bank | report | approve | new-question."""
from __future__ import annotations

import argparse
import json
import sys
from collections.abc import Sequence
from datetime import date
from pathlib import Path

from moodle_craft.moodle_course import moodle_specification
from moodle_craft.moodle_xml import to_moodle_xml
from moodle_craft.proposals import approve
from moodle_craft.report import audit_report
from moodle_craft.sources import coverage, verify_questions
from moodle_craft.spec import Spec, SpecError, load_spec
from moodle_craft.validate import Issue, validate_points, validate_traceability

TEMPLATE = '''# Propuesta de pregunta. Rellena los textos y deja el resto como está.
# Unidades: {units}
# Criterios de la rúbrica: {criteria}
# Fuentes: {sources}
# Verificación: "fuente#lugar#fragmento literal que aparece en ese lugar" (lugar: 12 = artículo, p3 = página, s5 = diapositiva)
id = "{id}"
model = "autor"
date = "{today}"
input = "Describe de dónde sale la pregunta"
status = "proposed"

[question]
n = {n}
prompt = "Escribe aquí la pregunta"
kind = "normal"   # "original" si la respuesta no sale de una fuente (por ejemplo, un problema tuyo): entonces no hace falta checks
answer = "Escribe aquí la respuesta esperada"
unit = "{unit}"
criterion = "{criterion}"
checks = ["fuente#artículo#fragmento"]
# Opcional: textos que Moodle corrige solo, con * como comodín. Sin esto, la corrige una persona.
# accept = ["*15*", "*quince*"]
'''


def _issues(spec: Spec) -> list[Issue]:
    return validate_points(spec) + validate_traceability(spec) + verify_questions(spec)


def _validate(args) -> int:
    issues = _issues(load_spec(args.course))
    for i in issues:
        print(f"{i.level.upper()} {i.code} ({i.ref}): {i.message}")
    errors = sum(i.level == "error" for i in issues)
    print(f"{errors} error(es), {len(issues) - errors} aviso(s).")
    return 1 if errors else 0


def _bank(args) -> int:
    spec = load_spec(args.course)
    args.out.write_text(to_moodle_xml(spec.questions, spec.name), encoding="utf-8")
    return 0


def _moodle_spec(args) -> int:
    spec = moodle_specification(load_spec(args.course))
    args.out.write_text(json.dumps(spec, ensure_ascii=False, indent=1), encoding="utf-8")
    return 0


def _report(args) -> int:
    spec = load_spec(args.course)
    args.out.write_text(audit_report(spec, _issues(spec), coverage(spec)), encoding="utf-8")
    return 0


def _approve(args) -> int:
    approve(args.course, args.proposal, args.by, args.date)
    print("Pregunta añadida al curso.")
    return 0


def _new_question(args) -> int:
    spec = load_spec(args.course)
    args.out.mkdir(parents=True, exist_ok=True)
    target = args.out / f"{args.id}.toml"
    if target.exists():
        raise SpecError(f"Ya existe {target}.")
    units = [u for m in spec.modules for u in m.units]
    target.write_text(TEMPLATE.format(
        id=args.id, today=date.today().isoformat(), n=max((q.n for q in spec.questions), default=0) + 1,
        units=", ".join(f"{u.id} ({u.title})" for u in units),
        criteria=", ".join(c.name for r in spec.rubrics for c in r.criteria),
        sources=", ".join(s.id for s in spec.sources),
        unit=units[0].id if units else "", criterion=spec.rubrics[0].criteria[0].name if spec.rubrics else "",
    ), encoding="utf-8")
    print(f"Plantilla creada en {target}")
    return 0


def _parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(prog="moodle_craft")
    sub = p.add_subparsers(dest="command", required=True)
    for name, fn, help_ in (("validate", _validate, "comprueba puntos, trazabilidad y fuentes"),
                            ("bank", _bank, "genera el banco de preguntas en XML de Moodle"),
                            ("moodle-spec", _moodle_spec, "genera el JSON de estructura del curso para Moodle"),
                            ("report", _report, "genera el informe de auditoría"),
                            ("approve", _approve, "aprueba una propuesta"),
                            ("new-question", _new_question, "crea una plantilla de propuesta")):
        s = sub.add_parser(name, help=help_)
        s.set_defaults(fn=fn)
        s.add_argument("course", type=Path, help="course.toml")
        if name in ("bank", "report", "moodle-spec"):
            s.add_argument("--out", type=Path, required=True)
        if name == "approve":
            s.add_argument("proposal", type=Path)
            s.add_argument("--by", required=True, help="quién aprueba")
            s.add_argument("--date", default=date.today().isoformat())
        if name == "new-question":
            s.add_argument("--id", required=True)
            s.add_argument("--out", type=Path, required=True, help="carpeta de destino")
    return p


def main(argv: Sequence[str] | None = None) -> int:
    try:
        args = _parser().parse_args(argv)
    except SystemExit as e:
        return int(e.code or 0)
    try:
        return args.fn(args)
    except SpecError as e:
        print(f"ERROR: {e}", file=sys.stderr)
        return 1
