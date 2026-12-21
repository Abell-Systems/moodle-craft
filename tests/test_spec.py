import tempfile
import unittest
from pathlib import Path

from moodle_craft.spec import SpecError, _parse_question, load_spec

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


class QuestionTypeTest(unittest.TestCase):
    BASE = {"n": 1, "prompt": "p", "kind": "normal", "answer": "a", "unit": "1.1", "criterion": "c"}

    def parse(self, **extra):
        return _parse_question({**self.BASE, **extra})

    def test_shouldDefaultToEssayWhenNoAcceptAndNoType(self):
        self.assertEqual(self.parse().qtype, "essay")

    def test_shouldDefaultToShortAnswerWhenAcceptIsSet(self):
        self.assertEqual(self.parse(accept=["*x*"]).qtype, "shortanswer")

    def test_shouldParseMultipleChoice(self):
        q = self.parse(type="multichoice", options=["a", "b", "c"], correct=2)
        self.assertEqual((q.qtype, q.options, q.correct), ("multichoice", ("a", "b", "c"), 2))

    def test_shouldRejectMultipleChoiceWhenCorrectIsOutOfRange(self):
        with self.assertRaises(SpecError) as ctx:
            self.parse(type="multichoice", options=["a", "b"], correct=3)
        self.assertIn("entre 1 y 2", str(ctx.exception))

    def test_shouldRejectMultipleChoiceWithOneOption(self):
        with self.assertRaises(SpecError):
            self.parse(type="multichoice", options=["a"], correct=1)

    def test_shouldRejectTrueFalseWhenCorrectIsNotBoolean(self):
        with self.assertRaises(SpecError):
            self.parse(type="truefalse", correct=1)

    def test_shouldRejectNumericalWithoutValue(self):
        with self.assertRaises(SpecError):
            self.parse(type="numerical")

    def test_shouldRejectUnknownType(self):
        with self.assertRaises(SpecError) as ctx:
            self.parse(type="matching")
        self.assertIn("matching", str(ctx.exception))

    CALC = dict(type="calculated", prompt="Compras {u} unidades a {p} euros.", formula="{u} * {p}",
                variables={"u": [1, 5], "p": [2, 9.5]})

    def test_shouldParseCalculatedQuestion(self):
        q = self.parse(**self.CALC)
        self.assertEqual((q.qtype, q.formula, q.variables, q.decimals, q.items),
                         ("calculated", "{u} * {p}", (("u", 1, 5), ("p", 2, 9.5)), 1, 10))

    def test_shouldRejectCalculatedWithUndeclaredVariable(self):
        with self.assertRaises(SpecError) as ctx:
            self.parse(**{**self.CALC, "formula": "{u} * {z}"})
        self.assertIn("z", str(ctx.exception))

    def test_shouldRejectCalculatedWhenPromptDoesNotUseAVariable(self):
        with self.assertRaises(SpecError) as ctx:
            self.parse(**{**self.CALC, "prompt": "Compras {u} unidades."})
        self.assertIn("p", str(ctx.exception))

    def test_shouldRejectCalculatedWhenFormulaCanDivideByZero(self):
        with self.assertRaises(SpecError) as ctx:
            self.parse(**{**self.CALC, "formula": "1 / ({u} - {u})"})
        self.assertIn("divide entre cero", str(ctx.exception))

    def test_shouldRejectCalculatedWithMalformedVariable(self):
        with self.assertRaises(SpecError) as ctx:
            self.parse(**{**self.CALC, "variables": {"u": 5, "p": [2, 9]}})
        self.assertIn("[mínimo, máximo]", str(ctx.exception))

    def test_shouldRejectShortAnswerWithoutAccept(self):
        with self.assertRaises(SpecError):
            self.parse(type="shortanswer")


if __name__ == "__main__":
    unittest.main()


class ApprovalFieldsTest(unittest.TestCase):
    def test_shouldReadApproverAndDateWhenQuestionHasThem(self):
        import tempfile
        text = (FIXTURE.read_text(encoding="utf-8")).replace(
            'n = 1\n', 'n = 1\norigin = "proposal:p1"\napproved_by = "Ana"\napproval_date = "2026-12-21"\n', 1)
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "sources").mkdir()
            for f in (FIXTURE.parent / "sources").iterdir():
                (Path(d) / "sources" / f.name).write_text(f.read_text(encoding="utf-8"), encoding="utf-8")
            (Path(d) / "course.toml").write_text(text, encoding="utf-8")
            q = load_spec(Path(d) / "course.toml").questions[0]
        self.assertEqual((q.origin, q.approved_by, q.approval_date), ("proposal:p1", "Ana", "2026-12-21"))
