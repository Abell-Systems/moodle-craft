"""Calculated questions: the formula check and the datasets (the numbers each student gets)."""
from __future__ import annotations

import ast
import operator
import random
import re

_OPS = {ast.Add: operator.add, ast.Sub: operator.sub, ast.Mult: operator.mul, ast.Div: operator.truediv, ast.Pow: operator.pow}
_WILDCARD = re.compile(r"\{(\w+)\}")


def wildcards(text: str) -> set[str]:
    return set(_WILDCARD.findall(text))


def evaluate(formula: str, values: dict[str, float]) -> float:
    """Evaluate `{a} * {b} + 2` with + - * / ** and parentheses only. Raises ValueError otherwise."""
    def walk(node):
        if isinstance(node, ast.Expression):
            return walk(node.body)
        if isinstance(node, ast.Constant) and isinstance(node.value, (int, float)) and not isinstance(node.value, bool):
            return node.value
        if isinstance(node, ast.BinOp) and type(node.op) in _OPS:
            return _OPS[type(node.op)](walk(node.left), walk(node.right))
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, (ast.USub, ast.UAdd)):
            return -walk(node.operand) if isinstance(node.op, ast.USub) else walk(node.operand)
        raise ValueError(f"la fórmula «{formula}» solo puede usar números, {{variables}}, + - * / ** y paréntesis")
    try:
        return walk(ast.parse(_WILDCARD.sub(lambda m: repr(values[m.group(1)]), formula), mode="eval"))
    except SyntaxError as e:
        raise ValueError(f"la fórmula «{formula}» no es válida") from e
    except ZeroDivisionError as e:
        raise ValueError(f"la fórmula «{formula}» divide entre cero con {values}") from e
    except OverflowError as e:
        raise ValueError(f"la fórmula «{formula}» da un número demasiado grande con {values}") from e


def datasets(variables: tuple[tuple[str, float, float], ...], decimals: int, items: int, seed: int) -> list[dict[str, float]]:
    """`items` reproducible sets of values, one value per variable in [min, max] with `decimals` decimals."""
    rng = random.Random(seed)
    scale = 10 ** decimals
    return [{name: rng.randint(round(lo * scale), round(hi * scale)) / scale for name, lo, hi in variables}
            for _ in range(items)]
