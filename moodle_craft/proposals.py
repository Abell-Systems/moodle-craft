"""AI proposals: a proposed question enters the spec only if all its checks pass."""
from __future__ import annotations

import json
import re
import tomllib
from dataclasses import dataclass, replace
from pathlib import Path

from moodle_craft.sources import verify_questions
from moodle_craft.spec import Question, SpecError, _parse_question, _require, load_spec
from moodle_craft.validate import validate_traceability


@dataclass(frozen=True)
class Proposal:
    id: str
    question: Question
    model: str
    date: str
    input: str
    status: str  # "proposed" | "approved" | "rejected"


def load_proposal(path: Path) -> Proposal:
    try:
        raw = tomllib.loads(path.read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError) as e:
        raise SpecError(f"No se puede leer la propuesta {path}: {e}") from e
    where = f"la propuesta {path.name}"
    pid = _require(raw, "id", where)
    question = _parse_question({**_require(raw, "question", where), "origin": f"proposal:{pid}"})
    return Proposal(pid, question, _require(raw, "model", where), _require(raw, "date", where),
                    _require(raw, "input", where), _require(raw, "status", where))


def _toml_block(q: Question) -> str:
    s = lambda v: json.dumps(v, ensure_ascii=False)
    checks = ", ".join(s(f"{c.source}#{c.article}#{c.fragment}") for c in q.checks)
    return (f"\n[[questions]]\nn = {q.n}\nprompt = {s(q.prompt)}\nkind = {s(q.kind)}\n"
            f"answer = {s(q.answer)}\nunit = {s(q.unit)}\ncriterion = {s(q.criterion)}\n"
            f"checks = [{checks}]\norigin = {s(q.origin)}\napproved_by = {s(q.approved_by)}\n"
            f"approval_date = {s(q.approval_date)}\nmodel = {s(q.model)}\n"
            f"proposed_on = {s(q.proposed_on)}\ninput = {s(q.input)}\n"
            + (f"accept = [{', '.join(s(a) for a in q.accept)}]\n" if q.accept else "")
            + (f"type = {s(q.type)}\n" if q.type else "")
            + (f"options = [{', '.join(s(o) for o in q.options)}]\n" if q.options else "")
            + (f"correct = {s(q.correct)}\n" if q.correct is not None else "")
            + (f"value = {q.value!r}\n" if q.value is not None else "")
            + (f"tolerance = {q.tolerance!r}\n" if q.tolerance else "")
            + (f"formula = {s(q.formula)}\n" if q.formula else "")
            + (f"variables = {{ {', '.join(f'{n} = [{lo!r}, {hi!r}]' for n, lo, hi in q.variables)} }}\n" if q.variables else "")
            + (f"decimals = {q.decimals}\nitems = {q.items}\n" if q.formula else ""))


def approve(spec_path: Path, proposal_path: Path, approver: str, date: str) -> None:
    proposal = load_proposal(proposal_path)
    if proposal.status != "proposed":
        raise SpecError(f"La propuesta {proposal.id} ya está en estado «{proposal.status}», no se puede aprobar.")
    spec = load_spec(spec_path)
    q = replace(proposal.question, approved_by=approver, approval_date=date,
                model=proposal.model, proposed_on=proposal.date, input=proposal.input)
    if any(e.n == q.n for e in spec.questions):
        raise SpecError(f"Ya existe la pregunta {q.n} en el curso.")
    candidate = replace(spec, questions=spec.questions + (q,))
    errors = [i for i in verify_questions(candidate) + validate_traceability(candidate)
              if i.ref == f"question:{q.n}" and i.level == "error"]
    if errors:
        raise SpecError("La propuesta no pasa las verificaciones: "
                        + "; ".join(f"{i.code} {i.message}" for i in errors))
    original = spec_path.read_text(encoding="utf-8")
    text = proposal_path.read_text(encoding="utf-8")
    spec_path.write_text(original + _toml_block(q), encoding="utf-8")
    try:
        proposal_path.write_text(re.sub(r'(?m)^status = "proposed"', 'status = "approved"', text, count=1), encoding="utf-8")
    except OSError:  # never leave a question approved while its proposal still says "proposed"
        spec_path.write_text(original, encoding="utf-8")
        raise
