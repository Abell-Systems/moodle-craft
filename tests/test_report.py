import unittest
from dataclasses import replace
from pathlib import Path

from moodle_craft.report import audit_report
from moodle_craft.sources import coverage, verify_questions
from moodle_craft.spec import load_spec
from moodle_craft.validate import Issue

FIXTURE = Path(__file__).parent / "fixtures" / "mini" / "course.toml"


class AuditReportTest(unittest.TestCase):
    def setUp(self):
        self.spec = load_spec(FIXTURE)
        self.cov = coverage(self.spec)

    def report(self, spec=None, issues=()):
        return audit_report(spec or self.spec, issues, self.cov)

    def test_shouldListEachQuestionWithOriginAndChecks(self):
        text = self.report()
        for q in self.spec.questions:
            self.assertIn(q.prompt, text)
        self.assertIn("convention-2026#2#quince días naturales", text)
        self.assertIn("author", text)

    def test_shouldQuoteFullCitedArticleWhenQuestionHasChecks(self):
        text = self.report()
        self.assertIn("> Art. 2 de convention-2026:", text)
        self.assertIn("por matrimonio o pareja de hecho.", text)

    def test_shouldBoldTheCitedFragmentInsideTheArticle(self):
        self.assertIn("tiene derecho a **quince días naturales** por matrimonio", self.report())

    def test_shouldBoldFragmentWhenCaseAndSpacingDiffer(self):
        q = replace(self.spec.questions[0], checks=(replace(self.spec.questions[0].checks[0], fragment="QUINCE   días naturales"),))
        text = self.report(replace(self.spec, questions=(q,)))
        self.assertIn("**quince días naturales**", text)

    def test_shouldShowOptionsWithTheCorrectOneInBoldWhenMultipleChoice(self):
        q = replace(self.spec.questions[0], type="multichoice", options=("uno", "dos"), correct=2)
        text = self.report(replace(self.spec, questions=(q,)))
        self.assertIn("1) uno · **2) dos**", text)

    def test_shouldShowFormulaRangesAndWorkedExampleWhenCalculated(self):
        q = replace(self.spec.questions[0], type="calculated", prompt="{a} y {b}", formula="{a} * {b}", decimals=0,
                    variables=(("a", 2, 2), ("b", 3, 3)), tolerance=0.01)
        text = self.report(replace(self.spec, questions=(q,)))
        self.assertIn("Fórmula: `{a} * {b}`; variables: a entre 2 y 2, b entre 3 y 3", text)
        self.assertIn("Ejemplo con a = 2, b = 3: 6", text)

    def test_shouldShowNumericalValueAndTolerance(self):
        q = replace(self.spec.questions[0], type="numerical", value=4.5, tolerance=0.05)
        self.assertIn("Valor correcto: 4.5 (tolerancia ±0.05)", self.report(replace(self.spec, questions=(q,))))

    def test_shouldSayThereIsNoSourceWhenQuestionIsOriginal(self):
        q = replace(self.spec.questions[0], kind="original", checks=())
        self.assertIn("Fuente: ninguna", self.report(replace(self.spec, questions=(q,))))

    def test_shouldCountQuestionsWithoutSourceInSummary(self):
        q = replace(self.spec.questions[0], kind="original", checks=())
        self.assertIn("1 sin fuente.", self.report(replace(self.spec, questions=(q,) + self.spec.questions[1:])))

    def test_shouldNotClaimNoSourceWhenQuestionHasChecks(self):
        self.assertNotIn("Fuente: ninguna", self.report())

    def test_shouldShowExpectedAnswer(self):
        self.assertIn(f"Respuesta esperada: {self.spec.questions[0].answer}", self.report())

    def test_shouldShowProposerAndApproverWhenQuestionComesFromProposal(self):
        q = replace(self.spec.questions[0], origin="proposal:p1", approved_by="Ana", approval_date="2026-12-21",
                    model="claude-sonnet-5-5", proposed_on="2026-12-20", input="Artículo 3")
        spec = replace(self.spec, questions=(q,) + self.spec.questions[1:])
        text = self.report(spec)
        self.assertIn("proposal:p1", text)
        self.assertIn("Ana", text)
        self.assertIn("2026-12-21", text)
        self.assertIn("claude-sonnet-5-5", text)
        self.assertIn("Artículo 3", text)

    def test_shouldShowErrorsFirstAndSummaryLast(self):
        issues = [Issue("warning", "W1", "aviso", "course"), Issue("error", "V003", "fallo", "question:1")]
        text = self.report(issues=issues)
        self.assertLess(text.index("V003"), text.index("W1"))
        self.assertLess(text.index("W1"), text.index(self.spec.questions[0].prompt))
        last = text.strip().splitlines()[-1]
        self.assertIn("1 error", last)

    def test_shouldListArticlesWithoutCoverage(self):
        text = self.report()
        self.assertIn("convention-2026", text)
        self.assertIn("art. 1, art. 3", text)


if __name__ == "__main__":
    unittest.main()
