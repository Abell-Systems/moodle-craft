import tempfile
import unittest
from pathlib import Path

from moodle_craft.spec import SpecError, load_spec

FIXTURE = Path(__file__).parent / "fixtures" / "mini" / "course.toml"


def write_temp(text: str) -> Path:
    directory = Path(tempfile.mkdtemp())
    path = directory / "course.toml"
    path.write_text(text, encoding="utf-8")
    return path


class LoadSpecTest(unittest.TestCase):
    def test_shouldLoadSpecWhenFileIsValid(self):
        spec = load_spec(FIXTURE)

        self.assertEqual(len(spec.questions), 3)
        self.assertEqual(len(spec.sources), 2)
        self.assertEqual(spec.total_points, 100)
        self.assertEqual(spec.base, FIXTURE.parent)

    def test_shouldParseChecksWhenQuestionHasThem(self):
        spec = load_spec(FIXTURE)

        check = spec.questions[0].checks[0]
        self.assertEqual(
            (check.source, check.article, check.fragment),
            ("convention-2026", "2", "quince días naturales"),
        )
        self.assertEqual(spec.questions[0].origin, "author")

    def test_shouldReadExercisePointsWhenModuleDeclaresThem(self):
        text = FIXTURE.read_text(encoding="utf-8").replace("points = 60", "points = 60\nexercise_points = 6")

        spec = load_spec(write_temp(text))

        self.assertEqual(spec.modules[0].exercise_points, 6)
        self.assertEqual(spec.modules[1].exercise_points, 0)

    def test_shouldKeepHashesInFragmentWhenSplittingChecks(self):
        text = FIXTURE.read_text(encoding="utf-8").replace(
            "convention-2026#2#quince días naturales", "convention-2026#2#a#b"
        )

        spec = load_spec(write_temp(text))

        self.assertEqual(spec.questions[0].checks[0].fragment, "a#b")

    def test_shouldRaiseSpecErrorWhenKeyIsMissing(self):
        text = FIXTURE.read_text(encoding="utf-8").replace('name = "Mini course"\n', "")

        with self.assertRaises(SpecError) as ctx:
            load_spec(write_temp(text))

        self.assertIn("name", str(ctx.exception))

    def test_shouldRaiseSpecErrorWhenQuestionIdsAreDuplicated(self):
        text = FIXTURE.read_text(encoding="utf-8").replace("n = 3", "n = 2")

        with self.assertRaises(SpecError) as ctx:
            load_spec(write_temp(text))

        self.assertIn("2", str(ctx.exception))

    def test_shouldRaiseSpecErrorWhenFileIsEmpty(self):
        with self.assertRaises(SpecError):
            load_spec(write_temp(""))

    def test_shouldRaiseSpecErrorWhenTomlIsMalformed(self):
        with self.assertRaises(SpecError):
            load_spec(write_temp("name = = ="))

    def test_shouldRaiseSpecErrorWhenCheckHasWrongFormat(self):
        text = FIXTURE.read_text(encoding="utf-8").replace(
            "convention-2026#2#quince días naturales", "convention-2026#2"
        )

        with self.assertRaises(SpecError) as ctx:
            load_spec(write_temp(text))

        self.assertIn("convention-2026#2", str(ctx.exception))

    def test_shouldRaiseSpecErrorWhenFileDoesNotExist(self):
        with self.assertRaises(SpecError):
            load_spec(Path("/nonexistent/course.toml"))


if __name__ == "__main__":
    unittest.main()
