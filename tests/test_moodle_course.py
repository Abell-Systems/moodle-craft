import unittest
from pathlib import Path

from moodle_craft.moodle_course import moodle_specification
from moodle_craft.spec import load_spec

FIXTURE = Path(__file__).parent / "fixtures" / "mini" / "course.toml"


def graded_total(section):
    exercises = section.get("exercises", {}).get("max", 0)
    return exercises + sum(item["max"] for item in section["graded_items"])


class MoodleSpecificationTest(unittest.TestCase):
    def setUp(self):
        self.spec = load_spec(FIXTURE)
        self.result = moodle_specification(self.spec)

    def test_shouldSumTo100PointsInMoodleSpecification(self):
        self.assertAlmostEqual(self.result["total_points"], 100)
        self.assertAlmostEqual(sum(graded_total(s) for s in self.result["sections"]), 100)

    def test_shouldCreateOneSectionPerModule(self):
        self.assertEqual([s["name"] for s in self.result["sections"]], ["Module 1", "Module 2"])
        self.assertEqual([a["name"] for a in self.result["sections"][0]["activities"]], ["1.1 Unit 1.1", "1.2 Unit 1.2"])

    def test_shouldCreateOneRubricPerDeliverableWithSpecPoints(self):
        item = self.result["sections"][0]["graded_items"][0]
        self.assertEqual(item["max"], 60)
        self.assertEqual([(c["name"], c["points"]) for c in item["criteria"]][0], ("Colección y preparación", 12))
        self.assertEqual(len(item["criteria"]), 5)

    def test_shouldCreateOneQuizPerModuleWithItsQuestionsNamedLikeTheBank(self):
        quizzes = [s.get("quiz") for s in self.result["sections"]]
        self.assertEqual(quizzes[0], {"name": "Cuestionario Module 1", "questions": ["P1", "P2", "P3"]})
        self.assertIsNone(quizzes[1])

    def test_shouldOmitQuizWhenModuleHasNoQuestions(self):
        from dataclasses import replace
        result = moodle_specification(replace(self.spec, questions=()))
        self.assertTrue(all("quiz" not in s for s in result["sections"]))

    def test_shouldKeepExercisePointsApartFromRubricPoints(self):
        from dataclasses import replace
        modules = (replace(self.spec.modules[0], exercise_points=6), self.spec.modules[1])
        rubric = replace(self.spec.rubrics[0], criteria=tuple(replace(c, points=10.8) for c in self.spec.rubrics[0].criteria))
        result = moodle_specification(replace(self.spec, modules=modules, rubrics=(rubric,)))
        section = result["sections"][0]
        self.assertEqual(section["exercises"]["max"], 6)
        self.assertAlmostEqual(graded_total(section), 60)


if __name__ == "__main__":
    unittest.main()
