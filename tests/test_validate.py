import unittest
from dataclasses import replace
from pathlib import Path

from moodle_craft.spec import Criterion, load_spec
from moodle_craft.validate import validate_points, validate_traceability

FIXTURE = Path(__file__).parent / "fixtures" / "mini" / "course.toml"


def codes(issues):
    return [issue.code for issue in issues]


class ValidatePointsTest(unittest.TestCase):
    def setUp(self):
        self.spec = load_spec(FIXTURE)

    def test_shouldReturnNoIssuesWhenPointsAreConsistent(self):
        self.assertEqual(validate_points(self.spec), [])

    def test_shouldReportP001WhenModulePointsDoNotSumToTotal(self):
        modules = (self.spec.modules[0], replace(self.spec.modules[1], points=39))
        spec = replace(self.spec, modules=modules)

        issues = validate_points(spec)

        self.assertEqual(codes(issues), ["P001"])
        self.assertEqual(issues[0].level, "error")
        self.assertIn("99", issues[0].message)

    def test_shouldReportP002WhenRubricDoesNotSumToModulePoints(self):
        rubric = self.spec.rubrics[0]
        criteria = (Criterion(rubric.criteria[0].name, 11),) + rubric.criteria[1:]
        spec = replace(self.spec, rubrics=(replace(rubric, criteria=criteria),))

        issues = validate_points(spec)

        self.assertEqual(codes(issues), ["P002"])
        self.assertEqual(issues[0].ref, "rubric:r1")

    def test_shouldAcceptDecimalsWhenDifferenceIsBelowTolerance(self):
        rubric = self.spec.rubrics[0]
        criteria = tuple(Criterion(c.name, p) for c, p in zip(rubric.criteria, (1.25, 1.25, 1.0, 1.0, 0.5)))
        module = replace(self.spec.modules[0], points=5.0)
        spec = replace(
            self.spec,
            total_points=45.004,
            modules=(module, self.spec.modules[1]),
            rubrics=(replace(rubric, criteria=criteria),),
        )

        self.assertEqual(validate_points(spec), [])

    def test_shouldAcceptRubricThatSumsModulePointsMinusExercisePoints(self):
        rubric = self.spec.rubrics[0]
        criteria = tuple(Criterion(c.name, p) for c, p in zip(rubric.criteria, (10.8, 10.8, 10.8, 10.8, 10.8)))
        module = replace(self.spec.modules[0], exercise_points=6)
        spec = replace(
            self.spec,
            modules=(module, self.spec.modules[1]),
            rubrics=(replace(rubric, criteria=criteria),),
        )

        self.assertEqual(validate_points(spec), [])

    def test_shouldReportP002WhenRubricSumsFullModulePointsButModuleHasExercises(self):
        module = replace(self.spec.modules[0], exercise_points=6)
        spec = replace(self.spec, modules=(module, self.spec.modules[1]))

        issues = validate_points(spec)

        self.assertEqual(codes(issues), ["P002"])
        self.assertIn("54", issues[0].message)

    def test_shouldReportP002WhenRubricModuleDoesNotExist(self):
        spec = replace(self.spec, rubrics=(replace(self.spec.rubrics[0], module="m9"),))

        issues = validate_points(spec)

        self.assertEqual(codes(issues), ["P002"])
        self.assertIn("m9", issues[0].message)


class ValidateTraceabilityTest(unittest.TestCase):
    def setUp(self):
        self.spec = load_spec(FIXTURE)

    def test_shouldReturnNoIssuesWhenEverythingIsTraceable(self):
        self.assertEqual(validate_traceability(self.spec), [])

    def test_shouldReportT001WhenOutcomeHasNoUnit(self):
        spec = replace(self.spec, outcomes=self.spec.outcomes + ("LO3",))

        issues = validate_traceability(spec)

        self.assertEqual(codes(issues), ["T001"])
        self.assertEqual(issues[0].ref, "outcome:LO3")

    def test_shouldReportT002WhenRubricCriterionHasNoEvidence(self):
        module = self.spec.modules[0]
        unit = replace(module.units[1], evidence_for=())
        spec = replace(self.spec, modules=(replace(module, units=(module.units[0], unit)), self.spec.modules[1]))

        issues = validate_traceability(spec)

        self.assertEqual(codes(issues), ["T002", "T002"])
        self.assertIn("Informe y verificación", issues[0].message)

    def test_shouldReportT004WhenTwoCriteriaShareAName(self):
        rubric = self.spec.rubrics[0]
        twin = replace(rubric.criteria[1], name=rubric.criteria[0].name)
        spec = replace(self.spec, rubrics=(replace(rubric, criteria=(rubric.criteria[0], twin) + rubric.criteria[2:]),))
        self.assertIn("T004", codes(validate_traceability(spec)))

    def test_shouldReportT003WhenQuestionReferencesMissingUnitOrCriterion(self):
        questions = (
            replace(self.spec.questions[0], unit="9.9"),
            replace(self.spec.questions[1], criterion="No existe"),
        ) + self.spec.questions[2:]
        spec = replace(self.spec, questions=questions)

        issues = validate_traceability(spec)

        self.assertEqual(codes(issues), ["T003", "T003"])
        self.assertEqual([i.ref for i in issues], ["question:1", "question:2"])


if __name__ == "__main__":
    unittest.main()
