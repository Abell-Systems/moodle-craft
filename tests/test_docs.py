import re
import shutil
import tempfile
import unittest
from pathlib import Path

from moodle_craft.spec import load_spec

ROOT = Path(__file__).parent.parent
MINI = Path(__file__).parent / "fixtures" / "mini"


class SpecFormatDocTest(unittest.TestCase):
    def test_shouldLoadFormatExampleWhenCopiedFromDocument(self):
        text = (ROOT / "docs" / "SPEC-FORMAT.md").read_text(encoding="utf-8")
        block = re.search(r"```toml\n(.*?)```", text, re.S).group(1)
        with tempfile.TemporaryDirectory() as d:
            shutil.copytree(MINI / "sources", Path(d) / "sources")
            (Path(d) / "course.toml").write_text(block, encoding="utf-8")
            spec = load_spec(Path(d) / "course.toml")
        self.assertEqual(len(spec.questions), 3)


if __name__ == "__main__":
    unittest.main()
