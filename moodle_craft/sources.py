"""Verify questions against the source documents. Messages are in Spanish."""
from __future__ import annotations

import re
import unicodedata
from pathlib import Path

from moodle_craft.spec import Spec, SpecError
from moodle_craft.validate import Issue

ABSENT = "ABSENT"
ORIGINAL = "original"  # kind of a question whose answer comes from the author, not from a source
MIN_FRAGMENT = 6  # shorter fragments match almost any article
_ARTICLE = re.compile(r"\*\*Art\. (\d+[a-z]?)\.[^*]*\*\*(.*?)(?=\n\n\*\*Art\.|\Z)", re.S)


def load_articles(path: Path) -> dict[str, str]:
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as e:
        raise SpecError(f"No se puede leer la fuente {path}: {e}") from e
    return {m.group(1): m.group(2).strip() for m in _ARTICLE.finditer(text)}


def normalize(text: str) -> str:
    text = unicodedata.normalize("NFC", text).replace("*", "").replace("_", "")
    return " ".join(text.split()).lower()


def load_sources(spec: Spec) -> dict[str, dict[str, str]]:
    loaded = {}
    for source in spec.sources:
        try:
            loaded[source.id] = load_articles(spec.base / source.file)
        except SpecError:
            pass  # reported as V001 where a question cites it
    return loaded


def verify_questions(spec: Spec) -> list[Issue]:
    sources = load_sources(spec)
    status = {s.id: s.status for s in spec.sources}
    issues: list[Issue] = []
    for sid, articles in sources.items():
        if not articles:
            issues.append(Issue("warning", "V008", f"La fuente «{sid}» no tiene ningún artículo reconocible (¿formato «**Art. N.**»?).", f"source:{sid}"))
    for q in spec.questions:
        ref = f"question:{q.n}"
        if q.kind == "deprecated" and not any(status.get(c.source) == "deprecated" for c in q.checks):
            issues.append(Issue("error", "V009", f"La pregunta {q.n} es de tipo deprecated, pero no cita ninguna fuente derogada.", ref))
        if not q.checks and q.kind != ORIGINAL:
            issues.append(Issue("error", "V004", f"La pregunta {q.n} no tiene ninguna verificación.", ref))
        for c in q.checks:
            fragment = normalize(c.fragment)
            if c.source != ABSENT and len(fragment) < MIN_FRAGMENT:
                issues.append(Issue(
                    "warning", "V007",
                    f"La pregunta {q.n}: el fragmento «{c.fragment}» es tan corto que casi cualquier artículo lo contiene.", ref))
            if c.source == ABSENT:
                found = [sid for sid, arts in sources.items() for t in arts.values() if fragment in normalize(t)]
                if found:
                    issues.append(Issue(
                        "error", "V005",
                        f"La pregunta {q.n} es de tipo ausente, pero «{c.fragment}» aparece en {found[0]}.", ref))
                continue
            if c.source not in sources:
                issues.append(Issue("error", "V001", f"La pregunta {q.n} cita la fuente «{c.source}», que no existe o no se puede leer.", ref))
            elif c.article not in sources[c.source]:
                issues.append(Issue("error", "V002", f"La pregunta {q.n} cita el artículo {c.article}, que no está en {c.source}.", ref))
            elif fragment not in normalize(sources[c.source][c.article]):
                issues.append(Issue("error", "V003", f"La pregunta {q.n}: «{c.fragment}» no aparece en el artículo {c.article} de {c.source}.", ref))
            elif status.get(c.source) == "deprecated" and q.kind != "deprecated":
                issues.append(Issue("error", "V006", f"La pregunta {q.n} cita {c.source}, que está derogada, y no es de tipo deprecated.", ref))
    return issues


def coverage(spec: Spec) -> dict[str, list[str]]:
    cited = {(c.source, c.article) for q in spec.questions for c in q.checks}
    return {
        sid: [a for a in arts if (sid, a) not in cited]
        for sid, arts in load_sources(spec).items()
    }
