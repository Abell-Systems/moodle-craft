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
        self.assertEqual(root.find("./question[@type='shortanswer']/questiontext/text").text, '¿a < b & "c" > d?')

    def test_shouldCreateOneCategoryPerUnit(self):
        root = self.parse(self.questions)
        cats = [c.text for c in root.iterfind("./question[@type='category']/category/text")]
        self.assertEqual(cats, ["$course$/top/Mini/1.1", "$course$/top/Mini/1.2"])

    def test_shouldCreateOneShortAnswerPerQuestion(self):
        root = self.parse(self.questions)
        self.assertEqual(len(root.findall("./question[@type='shortanswer']")), 3)
        answer = root.find("./question[@type='shortanswer']/answer")
        self.assertEqual(answer.get("fraction"), "100")
        self.assertEqual(answer.find("text").text, self.questions[0].answer)

    def test_shouldIncludeSourceInFeedback(self):
        root = self.parse(self.questions)
        feedback = root.find("./question[@type='shortanswer']/generalfeedback/text").text
        self.assertIn("convention-2026", feedback)
        self.assertIn("2", feedback)


if __name__ == "__main__":
    unittest.main()
