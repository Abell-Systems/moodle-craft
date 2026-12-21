"""Moodle XML question bank (short answer), one category per unit."""
from __future__ import annotations

import xml.etree.ElementTree as ET
from collections.abc import Sequence

from moodle_craft.spec import Question


def _text(parent: ET.Element, tag: str, value: str, **attrs: str) -> ET.Element:
    el = ET.SubElement(parent, tag, attrs)
    ET.SubElement(el, "text").text = value
    return el


def _feedback(q: Question) -> str:
    cites = list(dict.fromkeys(f"{c.source}, art. {c.article}" for c in q.checks if c.article != "-"))
    return "Fuente: " + "; ".join(cites) if cites else "Esta información no está en las fuentes."


def to_moodle_xml(questions: Sequence[Question], root_category: str) -> str:
    quiz = ET.Element("quiz")
    for unit in dict.fromkeys(q.unit for q in questions):
        cat = ET.SubElement(quiz, "question", type="category")
        _text(cat, "category", f"$course$/top/{root_category}/{unit}")
        for q in (q for q in questions if q.unit == unit):
            # Free-text answers cannot be matched by string: without `accept`, a teacher grades by hand.
            el = ET.SubElement(quiz, "question", type="shortanswer" if q.accept else "essay")
            _text(el, "name", f"P{q.n}")
            _text(el, "questiontext", q.prompt, format="html")
            _text(el, "generalfeedback", _feedback(q), format="html")
            ET.SubElement(el, "defaultgrade").text = "1"
            if q.accept:
                ET.SubElement(el, "usecase").text = "0"
                for a in q.accept:
                    _text(el, "answer", a, fraction="100")
            else:
                ET.SubElement(el, "responseformat").text = "editor"
                _text(el, "graderinfo", q.answer, format="html")
    ET.indent(quiz)
    return ET.tostring(quiz, encoding="unicode", xml_declaration=False).join(['<?xml version="1.0" encoding="UTF-8"?>\n', "\n"])
