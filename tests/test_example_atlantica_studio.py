import unittest
from pathlib import Path

from moodle_craft.sources import verify_questions
from moodle_craft.spec import load_spec
from moodle_craft.validate import validate_points, validate_traceability

EXAMPLE = Path(__file__).parent.parent / "examples" / "atlantica-studio" / "course.toml"


class AtlanticaStudioExampleTest(unittest.TestCase):
    def test_shouldValidateWithoutErrorsWhenLoadingAtlanticaStudioExample(self):
        spec = load_spec(EXAMPLE)
        self.assertEqual(len(spec.questions), 13)
        issues = validate_points(spec) + validate_traceability(spec) + verify_questions(spec)
        self.assertEqual(issues, [])


if __name__ == "__main__":
    unittest.main()
