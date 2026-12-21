import unittest


class SmokeTest(unittest.TestCase):
    def test_shouldImportPackageWhenTestsRun(self):
        import moodle_craft  # noqa: F401


if __name__ == "__main__":
    unittest.main()
