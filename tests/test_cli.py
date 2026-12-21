import contextlib
import io
import shutil
import tempfile
import unittest
from pathlib import Path

from moodle_craft.cli import main
from moodle_craft.proposals import load_proposal

MINI = Path(__file__).parent / "fixtures" / "mini"


def run(*argv):
    out, err = io.StringIO(), io.StringIO()
    with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = main([str(a) for a in argv])
    return code, out.getvalue() + err.getvalue()


class CliTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = Path(tmp.name)
        shutil.copytree(MINI, self.dir / "course")
        self.course = self.dir / "course" / "course.toml"

    def break_course(self):
        text = self.course.read_text(encoding="utf-8").replace("quince días naturales", "veinte días")
        self.course.write_text(text, encoding="utf-8")

    def test_validateShouldReturn0WhenAllChecksPass(self):
        self.assertEqual(run("validate", self.course)[0], 0)

    def test_validateShouldReturn1AndListCodesWhenThereAreErrors(self):
        self.break_course()
        code, output = run("validate", self.course)
        self.assertEqual(code, 1)
        self.assertIn("V003", output)

    def test_validateShouldReturn1WhenSpecIsUnreadable(self):
        code, output = run("validate", self.dir / "nope.toml")
        self.assertEqual(code, 1)
        self.assertIn("nope.toml", output)

    def test_shouldReturn2WhenUsageIsIncorrect(self):
        self.assertEqual(run("bogus")[0], 2)

    def test_bankShouldWriteXmlToGivenPath(self):
        out = self.dir / "bank.xml"
        self.assertEqual(run("bank", self.course, "--out", out)[0], 0)
        self.assertTrue(out.read_text(encoding="utf-8").startswith("<?xml"))

    def test_moodleSpecShouldWriteJsonWithOneSectionPerModule(self):
        import json
        out = self.dir / "course.json"
        self.assertEqual(run("moodle-spec", self.course, "--out", out)[0], 0)
        self.assertEqual(len(json.loads(out.read_text(encoding="utf-8"))["sections"]), 2)

    def test_reportShouldWriteMarkdown(self):
        out = self.dir / "report.md"
        self.assertEqual(run("report", self.course, "--out", out)[0], 0)
        self.assertIn("# Informe de auditoría", out.read_text(encoding="utf-8"))

    def test_approveShouldReturn1WhenCheckFails(self):
        proposal = self.dir / "p.toml"
        self.assertEqual(run("new-question", self.course, "--id", "p", "--out", self.dir)[0], 0)
        code, output = run("approve", self.course, proposal, "--by", "Ana")
        self.assertEqual(code, 1)
        self.assertIn("V001", output)

    def test_newQuestionShouldWriteProposalTemplateThatLoadProposalCanRead(self):
        self.assertEqual(run("new-question", self.course, "--id", "p1", "--out", self.dir)[0], 0)
        text = (self.dir / "p1.toml").read_text(encoding="utf-8")
        proposal = load_proposal(self.dir / "p1.toml")
        self.assertEqual((proposal.id, proposal.status, proposal.question.n), ("p1", "proposed", 4))
        for hint in ("1.1", "Citas y fuentes", "convention-2026"):
            self.assertIn(hint, text)

    def test_newQuestionShouldReturn1WhenIdAlreadyExists(self):
        run("new-question", self.course, "--id", "p1", "--out", self.dir)
        self.assertEqual(run("new-question", self.course, "--id", "p1", "--out", self.dir)[0], 1)


if __name__ == "__main__":
    unittest.main()
