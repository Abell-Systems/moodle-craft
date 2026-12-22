import tempfile
import unittest
from dataclasses import replace
from pathlib import Path

from moodle_craft.sources import coverage, load_articles, normalize, verify_questions
from moodle_craft.spec import Check, SpecError, load_spec

FIXTURE = Path(__file__).parent / "fixtures" / "mini" / "course.toml"


def codes(issues):
    return [issue.code for issue in issues]


def with_question(spec, n, **changes):
    questions = tuple(replace(q, **changes) if q.n == n else q for q in spec.questions)
    return replace(spec, questions=questions)


class LoadArticlesTest(unittest.TestCase):
    def test_shouldKeyArticlesByNumberWhenLoadingSource(self):
        articles = load_articles(FIXTURE.parent / "sources" / "convention-2026.md")
        self.assertEqual(list(articles), ["1", "2", "3"])
        self.assertIn("quince días naturales", articles["2"])

    def test_shouldSupportLetteredArticles(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        path = Path(tmp.name) / "lettered.md"
        path.write_text("**Art. 12. Uno.** texto uno\n\n**Art. 12a. Dos.** texto dos\n", encoding="utf-8")
        self.assertEqual(list(load_articles(path)), ["12", "12a"])

    def test_shouldRaiseSpecErrorWhenFileIsMissing(self):
        with self.assertRaises(SpecError):
            load_articles(FIXTURE.parent / "sources" / "nope.md")


class NormalizeTest(unittest.TestCase):
    def test_shouldStripBoldAndCollapseWhitespaceAndLowercase(self):
        self.assertEqual(normalize("**Quince**  días\n naturales_"), "quince días naturales")

    def test_shouldMatchComposedAndPrecomposedAccents(self):
        self.assertEqual(normalize("d\u0069\u0301as"), normalize("d\u00edas"))


class VerifyQuestionsTest(unittest.TestCase):
    def setUp(self):
        self.spec = load_spec(FIXTURE)

    def check(self, source, article, fragment):
        return (Check(source, article, fragment),)

    def test_shouldPassWhenFragmentIsInArticle(self):
        self.assertEqual(verify_questions(self.spec), [])

    def test_shouldReportV001WhenSourceDoesNotExist(self):
        spec = with_question(self.spec, 1, checks=self.check("nope", "2", "texto largo"))
        self.assertEqual(codes(verify_questions(spec)), ["V001"])

    def test_shouldReportV002WhenArticleDoesNotExistWithoutRaising(self):
        spec = with_question(self.spec, 1, checks=self.check("convention-2026", "99", "texto largo"))
        self.assertEqual(codes(verify_questions(spec)), ["V002"])

    def test_shouldReportV003WhenFragmentIsNotFound(self):
        spec = with_question(self.spec, 1, checks=self.check("convention-2026", "2", "veinte días"))
        self.assertEqual(codes(verify_questions(spec)), ["V003"])

    def test_shouldWarnV007WhenFragmentIsTooShort(self):
        spec = with_question(self.spec, 1, checks=self.check("convention-2026", "2", "de"))
        self.assertEqual(codes(verify_questions(spec)), ["V007"])

    def test_shouldIgnoreBoldAndLineBreaksWhenComparing(self):
        spec = with_question(self.spec, 1, checks=self.check("convention-2026", "2", "**quince**\ndías  naturales"))
        self.assertEqual(verify_questions(spec), [])

    def test_shouldReportV004WhenQuestionHasNoChecks(self):
        spec = with_question(self.spec, 1, checks=())
        self.assertEqual(codes(verify_questions(spec)), ["V004"])

    def test_shouldAcceptQuestionWithoutChecksWhenKindIsOriginal(self):
        spec = with_question(self.spec, 1, checks=(), kind="original")
        self.assertEqual(verify_questions(spec), [])

    def test_shouldStillVerifyChecksWhenOriginalQuestionHasThem(self):
        spec = with_question(self.spec, 1, kind="original", checks=self.check("convention-2026", "2", "veinte días"))
        self.assertEqual(codes(verify_questions(spec)), ["V003"])

    def test_shouldReportV005WhenAbsentQuestionAppearsInAnySource(self):
        spec = with_question(self.spec, 3, checks=self.check("ABSENT", "-", "VACACIONES son de"))
        self.assertEqual(codes(verify_questions(spec)), ["V005"])

    def test_shouldSearchAbsentFragmentLiterallyNotAsRegex(self):
        spec = with_question(self.spec, 3, checks=self.check("ABSENT", "-", "días.*naturales"))
        self.assertEqual(verify_questions(spec), [])

    def test_shouldReportV006WhenNormalQuestionCitesDeprecatedSource(self):
        spec = with_question(self.spec, 1, checks=self.check("convention-2024", "2", "diez días naturales"))
        self.assertEqual(codes(verify_questions(spec)), ["V006"])

    def test_shouldReportV009WhenDeprecatedQuestionCitesOnlyCurrentSources(self):
        spec = with_question(self.spec, 2, checks=self.check("convention-2026", "2", "quince días naturales"))
        self.assertEqual(codes(verify_questions(spec)), ["V009"])

    def test_shouldWarnV008WhenSourceHasNoRecognisableArticles(self):
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "sources").mkdir()
            (Path(d) / "sources" / "convention-2026.md").write_text("Artículo 1. Texto sin el formato esperado.", encoding="utf-8")
            (Path(d) / "sources" / "convention-2024.md").write_text("**Art. 2. X.** diez días naturales", encoding="utf-8")
            spec = replace(self.spec, base=Path(d))
            issues = verify_questions(replace(spec, questions=()))
        self.assertEqual([(i.code, i.level, i.ref) for i in issues], [("V008", "warning", "source:convention-2026")])

    def test_shouldAcceptDeprecatedSourceWhenQuestionKindIsDeprecated(self):
        self.assertEqual(self.spec.questions[1].kind, "deprecated")
        self.assertEqual(verify_questions(self.spec), [])


class CoverageTest(unittest.TestCase):
    def test_shouldListArticlesWithoutQuestionsInCoverage(self):
        cov = coverage(load_spec(FIXTURE))
        self.assertEqual(cov, {"convention-2026": ["1", "3"], "convention-2024": ["1", "3"]})


if __name__ == "__main__":
    unittest.main()
