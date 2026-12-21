import os
import shutil
import tempfile
import unittest
from pathlib import Path

from moodle_craft.proposals import approve, load_proposal
from moodle_craft.spec import SpecError, load_spec

MINI = Path(__file__).parent / "fixtures" / "mini"

PROPOSAL = '''id = "p1"
model = "claude-sonnet-5-5"
date = "2026-12-20"
input = "Artículo 3 del convenio"
status = "proposed"

[question]
n = 4
prompt = "¿Cuántos días de vacaciones hay?"
kind = "normal"
answer = "30 días naturales"
unit = "1.1"
criterion = "Citas y fuentes"
checks = ["convention-2026#3#treinta días naturales"]
'''


class ProposalsTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = Path(tmp.name)
        shutil.copytree(MINI, self.dir / "course")
        self.spec_path = self.dir / "course" / "course.toml"
        self.proposal_path = self.dir / "p1.toml"
        self.proposal_path.write_text(PROPOSAL, encoding="utf-8")

    def test_shouldLoadProposalWhenFileIsValid(self):
        p = load_proposal(self.proposal_path)
        self.assertEqual((p.id, p.status, p.question.n), ("p1", "proposed", 4))

    def test_shouldAddQuestionWhenChecksPass(self):
        approve(self.spec_path, self.proposal_path, "Ana", "2026-12-21")
        q = load_spec(self.spec_path).questions[-1]
        self.assertEqual((q.n, q.origin), (4, "proposal:p1"))
        self.assertEqual(q.checks[0].fragment, "treinta días naturales")

    def test_shouldRejectAndLeaveSpecUntouchedWhenCheckFails(self):
        self.proposal_path.write_text(PROPOSAL.replace("treinta días", "cuarenta días"), encoding="utf-8")
        before = self.spec_path.read_text(encoding="utf-8")
        with self.assertRaises(SpecError) as ctx:
            approve(self.spec_path, self.proposal_path, "Ana", "2026-12-21")
        self.assertIn("V003", str(ctx.exception))
        self.assertEqual(self.spec_path.read_text(encoding="utf-8"), before)
        self.assertIn('status = "proposed"', self.proposal_path.read_text(encoding="utf-8"))

    def test_shouldKeepAcceptAndApproveWhenOnlyWarningsRemain(self):
        text = PROPOSAL.replace("treinta días naturales\"]", 'días"]\naccept = ["*30*", "*treinta*"]')
        self.proposal_path.write_text(text, encoding="utf-8")
        approve(self.spec_path, self.proposal_path, "Ana", "2026-12-21")
        self.assertEqual(load_spec(self.spec_path).questions[-1].accept, ("*30*", "*treinta*"))

    def test_shouldCopyModelDateAndInputIntoSpecWhenApproving(self):
        approve(self.spec_path, self.proposal_path, "Ana", "2026-12-21")
        q = load_spec(self.spec_path).questions[-1]
        self.assertEqual((q.model, q.proposed_on, q.input),
                         ("claude-sonnet-5-5", "2026-12-20", "Artículo 3 del convenio"))

    def test_shouldRestoreSpecWhenProposalCannotBeMarkedApproved(self):
        before = self.spec_path.read_text(encoding="utf-8")
        self.proposal_path.chmod(0o444)
        self.addCleanup(self.proposal_path.chmod, 0o644)
        if os.access(self.proposal_path, os.W_OK):
            self.skipTest("file permissions are not enforced here (running as root)")
        with self.assertRaises(OSError):
            approve(self.spec_path, self.proposal_path, "Ana", "2026-12-21")
        self.assertEqual(self.spec_path.read_text(encoding="utf-8"), before)

    def test_shouldKeepTypeAndOptionsWhenApprovingMultipleChoice(self):
        text = PROPOSAL.replace('checks = ["convention-2026#3#treinta días naturales"]',
                                'checks = ["convention-2026#3#treinta días naturales"]\ntype = "multichoice"\noptions = ["20", "30"]\ncorrect = 2')
        self.proposal_path.write_text(text, encoding="utf-8")
        approve(self.spec_path, self.proposal_path, "Ana", "2026-12-21")
        q = load_spec(self.spec_path).questions[-1]
        self.assertEqual((q.qtype, q.options, q.correct), ("multichoice", ("20", "30"), 2))

    def test_shouldKeepNumericalValueAndToleranceWhenApproving(self):
        text = PROPOSAL.replace('checks = ["convention-2026#3#treinta días naturales"]',
                                'checks = ["convention-2026#3#treinta días naturales"]\ntype = "numerical"\nvalue = 30.0\ntolerance = 0.5')
        self.proposal_path.write_text(text, encoding="utf-8")
        approve(self.spec_path, self.proposal_path, "Ana", "2026-12-21")
        q = load_spec(self.spec_path).questions[-1]
        self.assertEqual((q.qtype, q.value, q.tolerance), ("numerical", 30.0, 0.5))

    def test_shouldKeepCalculatedFieldsWhenApproving(self):
        text = PROPOSAL.replace('prompt = "¿Cuántos días de vacaciones hay?"', 'prompt = "{a} días"').replace(
            'checks = ["convention-2026#3#treinta días naturales"]',
            'checks = ["convention-2026#3#treinta días naturales"]\ntype = "calculated"\nformula = "{a} * 2"\n'
            'variables = { a = [1, 5] }\ndecimals = 0\nitems = 5\ntolerance = 0.01')
        self.proposal_path.write_text(text, encoding="utf-8")
        approve(self.spec_path, self.proposal_path, "Ana", "2026-12-21")
        q = load_spec(self.spec_path).questions[-1]
        self.assertEqual((q.qtype, q.formula, q.variables, q.decimals, q.items, q.tolerance),
                         ("calculated", "{a} * 2", (("a", 1, 5), ), 0, 5, 0.01))

    def test_shouldRecordApproverAndDate(self):
        approve(self.spec_path, self.proposal_path, "Ana", "2026-12-21")
        q = load_spec(self.spec_path).questions[-1]
        self.assertEqual((q.approved_by, q.approval_date), ("Ana", "2026-12-21"))
        self.assertIn('status = "approved"', self.proposal_path.read_text(encoding="utf-8"))

    def test_shouldNotApproveSameProposalTwice(self):
        approve(self.spec_path, self.proposal_path, "Ana", "2026-12-21")
        with self.assertRaises(SpecError):
            approve(self.spec_path, self.proposal_path, "Ana", "2026-12-22")
        self.assertEqual(len(load_spec(self.spec_path).questions), 4)

    def test_shouldRejectWhenQuestionNumberAlreadyExists(self):
        self.proposal_path.write_text(PROPOSAL.replace("n = 4", "n = 1"), encoding="utf-8")
        with self.assertRaises(SpecError):
            approve(self.spec_path, self.proposal_path, "Ana", "2026-12-21")


if __name__ == "__main__":
    unittest.main()
