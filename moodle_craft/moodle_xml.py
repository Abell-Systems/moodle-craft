"""Moodle XML question bank (short answer), one category per unit."""
from __future__ import annotations

import xml.etree.ElementTree as ET
from collections.abc import Sequence

from moodle_craft.calculated import datasets
from moodle_craft.sources import label
from moodle_craft.spec import Question


def _text(parent: ET.Element, tag: str, value: str, **attrs: str) -> ET.Element:
    el = ET.SubElement(parent, tag, attrs)
    ET.SubElement(el, "text").text = value
    return el


def _feedback(q: Question) -> str:
    cites = list(dict.fromkeys(f"{c.source}, {label(c.article)}" for c in q.checks if c.article != "-"))
    if cites:
        return "Fuente: " + "; ".join(cites)
    return "Esta información no está en las fuentes." if q.kind == "absent" else ""


def _calculated(el: ET.Element, q: Question) -> None:
    for tag, value in (("synchronize", "0"), ("single", "0"), ("answernumbering", "abc"), ("shuffleanswers", "0"),
                       ("unitgradingtype", "0"), ("unitpenalty", "0.1"), ("showunits", "3"), ("unitsleft", "0")):
        ET.SubElement(el, tag).text = value
    answer = _text(el, "answer", q.formula, fraction="100")
    for tag, value in (("tolerance", f"{q.tolerance:g}"), ("tolerancetype", "1"),  # 1 = relative
                       ("correctanswerformat", "1"), ("correctanswerlength", "2")):
        ET.SubElement(answer, tag).text = value
    _text(answer, "feedback", "", format="html")
    sets = datasets(q.variables, q.decimals, q.items, q.n)  # seeded with the question number: the same build gives the same numbers
    definitions = ET.SubElement(el, "dataset_definitions")
    for name, lo, hi in q.variables:
        d = ET.SubElement(definitions, "dataset_definition")
        _text(d, "status", "private")
        _text(d, "name", name)
        ET.SubElement(d, "type").text = "calculated"
        _text(d, "distribution", "uniform")
        _text(d, "minimum", f"{lo:g}")
        _text(d, "maximum", f"{hi:g}")
        _text(d, "decimals", str(q.decimals))
        ET.SubElement(d, "itemcount").text = str(q.items)
        items = ET.SubElement(d, "dataset_items")
        for i, values in enumerate(sets, 1):
            item = ET.SubElement(items, "dataset_item")
            ET.SubElement(item, "number").text = str(i)
            ET.SubElement(item, "value").text = f"{values[name]:.{q.decimals}f}"
        ET.SubElement(d, "number_of_items").text = str(q.items)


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
            elif q.qtype == "calculated":
                _calculated(el, q)
            elif q.qtype == "numerical":
                answer = _text(el, "answer", f"{q.value:g}", fraction="100")
                ET.SubElement(answer, "tolerance").text = f"{q.tolerance:g}"
            else:
                ET.SubElement(el, "responseformat").text = "editor"
                _text(el, "graderinfo", q.answer, format="html")
    ET.indent(quiz)
    return ET.tostring(quiz, encoding="unicode", xml_declaration=False).join(['<?xml version="1.0" encoding="UTF-8"?>\n', "\n"])
