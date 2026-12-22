import unittest

from moodle_craft.calculated import datasets, evaluate, wildcards


class CalculatedTest(unittest.TestCase):
    def test_shouldEvaluateArithmeticWithWildcards(self):
        self.assertAlmostEqual(evaluate("{a} * {b} + 2 ** 2 / (1 + 1)", {"a": 3, "b": 4}), 14)

    def test_shouldRejectFunctionCallsAndNames(self):
        for formula in ("__import__('os')", "abs({a})", "{a} + x"):
            with self.assertRaises(ValueError):
                evaluate(formula, {"a": 1})

    def test_shouldRaiseValueErrorWhenDividingByZero(self):
        with self.assertRaises(ValueError) as ctx:
            evaluate("1 / {a}", {"a": 0})
        self.assertIn("divide entre cero", str(ctx.exception))

    def test_shouldFindWildcards(self):
        self.assertEqual(wildcards("{a} y {precio} y {a}"), {"a", "precio"})

    def test_shouldGenerateSameDatasetsWhenSeedRepeats(self):
        v = (("a", 1, 10),)
        self.assertEqual(datasets(v, 1, 5, 7), datasets(v, 1, 5, 7))
        self.assertNotEqual(datasets(v, 1, 5, 7), datasets(v, 1, 5, 8))

    def test_shouldKeepValuesInsideRangeAndDecimals(self):
        for values in datasets((("a", 2, 3),), 1, 50, 1):
            self.assertTrue(2 <= values["a"] <= 3)
            self.assertEqual(values["a"], round(values["a"], 1))


if __name__ == "__main__":
    unittest.main()
