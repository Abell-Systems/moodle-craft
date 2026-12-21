import unittest
import xml.etree.ElementTree as ET
from dataclasses import replace
from pathlib import Path

from moodle_craft.moodle_xml import to_moodle_xml
from moodle_craft.spec import load_spec

FIXTURE = Path(__file__).parent / "fixtures" / "mini" / "course.toml"


class MoodleXmlTest(unittest.TestCase):
    def setUp(self):
        self.questions = load_spec(FIXTURE).questions

    def parse(self, questions):
        return ET.fromstring(to_moodle_xml(questions, "Mini"))

    def test_shouldProduceWellFormedXmlWhenTextHasSpecialCharacters(self):
        q = replace(self.questions[0], prompt='¿a < b & "c" > d?', answer="x & y")
        root = self.parse((q,))
        self.assertEqual(root.find("./question[@type='essay']/questiontext/text").text, '¿a < b & "c" > d?')

    def test_shouldCreateOneCategoryPerUnit(self):
        root = self.parse(self.questions)
        cats = [c.text for c in root.iterfind("./question[@type='category']/category/text")]
        self.assertEqual(cats, ["$course$/top/Mini/1.1", "$course$/top/Mini/1.2"])

    def test_shouldCreateShortAnswerWithOneAnswerPerAcceptedTextWhenAcceptIsSet(self):
        q = replace(self.questions[0], accept=("*15*", "*quince*"))
        root = self.parse((q,))
        texts = [a.find("text").text for a in root.findall("./question[@type='shortanswer']/answer")]
        self.assertEqual(texts, ["*15*", "*quince*"])
        self.assertEqual(root.find("./question/answer").get("fraction"), "100")

    def test_shouldCreateEssayWithAnswerForGraderWhenAcceptIsEmpty(self):
        q = replace(self.questions[0], accept=())
        root = self.parse((q,))
        self.assertEqual(root.findall("./question[@type='shortanswer']"), [])
        self.assertEqual(root.find("./question[@type='essay']/graderinfo/text").text, q.answer)

    def test_shouldCiteEachArticleOnceInFeedbackWhenSeveralChecksShareIt(self):
        c = self.questions[0].checks[0]
        q = replace(self.questions[0], checks=(c, replace(c, fragment="matrimonio")))
        feedback = self.parse((q,)).find(".//generalfeedback/text").text
        self.assertEqual(feedback.count(f"{c.source}, art. {c.article}"), 1)

    def one(self, **changes):
        return self.parse((replace(self.questions[0], accept=(), **changes),)).find("./question[@type!='category']")

    def test_shouldCreateMultipleChoiceWithOneFullCreditAnswer(self):
        el = self.one(type="multichoice", options=("uno", "dos", "tres"), correct=2)
        self.assertEqual(el.get("type"), "multichoice")
        self.assertEqual([(a.get("fraction"), a.find("text").text) for a in el.findall("answer")],
                         [("0", "uno"), ("100", "dos"), ("0", "tres")])
        self.assertEqual(el.find("single").text, "true")

    def test_shouldCreateTrueFalseWithTheRightValueAtFullCredit(self):
        el = self.one(type="truefalse", correct=False)
        self.assertEqual([(a.find("text").text, a.get("fraction")) for a in el.findall("answer")],
                         [("true", "0"), ("false", "100")])

    def test_shouldCreateNumericalWithToleranceWhenTypeIsNumerical(self):
        el = self.one(type="numerical", value=4.5, tolerance=0.05)
        self.assertEqual(el.get("type"), "numerical")
        answer = el.find("answer")
        self.assertEqual((answer.find("text").text, answer.find("tolerance").text, answer.get("fraction")), ("4.5", "0.05", "100"))

    def test_shouldCreateCalculatedWithFormulaAndOneDatasetPerVariable(self):
        el = self.one(type="calculated", prompt="{u} por {p}", formula="{u} * {p}", tolerance=0.01, items=4,
                      variables=(("u", 1, 5), ("p", 2, 9.5)))
        self.assertEqual(el.get("type"), "calculated")
        answer = el.find("answer")
        self.assertEqual((answer.find("text").text, answer.find("tolerance").text, answer.find("tolerancetype").text),
                         ("{u} * {p}", "0.01", "1"))
        definitions = el.findall("./dataset_definitions/dataset_definition")
        self.assertEqual([d.find("name/text").text for d in definitions], ["u", "p"])
        self.assertEqual(len(definitions[0].findall("./dataset_items/dataset_item")), 4)
        self.assertEqual(definitions[1].find("itemcount").text, "4")

    def test_shouldGiveSameNumbersWhenBankIsBuiltTwice(self):
        q = replace(self.questions[0], accept=(), type="calculated", prompt="{u}", formula="{u}", variables=(("u", 1, 100),))
        self.assertEqual(to_moodle_xml((q,), "M"), to_moodle_xml((q,), "M"))

    def test_shouldIncludeSourceInFeedback(self):
        root = self.parse(self.questions)
        feedback = root.find("./question[@type='essay']/generalfeedback/text").text
        self.assertIn("convention-2026", feedback)
        self.assertIn("2", feedback)


if __name__ == "__main__":
    unittest.main()
