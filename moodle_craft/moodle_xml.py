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
    if cites:
        return "Fuente: " + "; ".join(cites)
    return "Esta información no está en las fuentes." if q.kind == "absent" else ""


def to_moodle_xml(questions: Sequence[Question], root_category: str) -> str:
    quiz = ET.Element("quiz")
    for unit in dict.fromkeys(q.unit for q in questions):
        cat = ET.SubElement(quiz, "question", type="category")
        _text(cat, "category", f"$course$/top/{root_category}/{unit}")
        for q in (q for q in questions if q.unit == unit):
            # Free-text answers cannot be matched by string: without `accept`, a teacher grades by hand.
            el = ET.SubElement(quiz, "question", type=q.qtype)
            _text(el, "name", f"P{q.n}")
            _text(el, "questiontext", q.prompt, format="html")
            _text(el, "generalfeedback", _feedback(q), format="html")
            ET.SubElement(el, "defaultgrade").text = "1"
            if q.qtype == "shortanswer":
                ET.SubElement(el, "usecase").text = "0"
                for a in q.accept:
                    _text(el, "answer", a, fraction="100")
            elif q.qtype == "multichoice":
                ET.SubElement(el, "single").text = "true"
                ET.SubElement(el, "shuffleanswers").text = "true"
                ET.SubElement(el, "answernumbering").text = "abc"
                for i, option in enumerate(q.options, 1):
                    _text(el, "answer", option, fraction="100" if i == q.correct else "0", format="html")
            elif q.qtype == "truefalse":
                for value in (True, False):
                    _text(el, "answer", str(value).lower(), fraction="100" if value == q.correct else "0")
            elif q.qtype == "numerical":
                answer = _text(el, "answer", f"{q.value:g}", fraction="100")
                ET.SubElement(answer, "tolerance").text = f"{q.tolerance:g}"
            else:
                ET.SubElement(el, "responseformat").text = "editor"
                _text(el, "graderinfo", q.answer, format="html")
    ET.indent(quiz)
    return ET.tostring(quiz, encoding="unicode", xml_declaration=False).join(['<?xml version="1.0" encoding="UTF-8"?>\n', "\n"])
