//! Calculated questions: the formula and the numbers each student gets.

use std::collections::{BTreeMap, BTreeSet};

use crate::question::Variable;

/// The `{names}` used in a text.
pub fn wildcards(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        match after.find('}') {
            Some(end) if !after[..end].is_empty() && after[..end].chars().all(|c| c.is_alphanumeric() || c == '_') => {
                found.insert(after[..end].to_string());
                rest = &after[end + 1..];
            }
            _ => rest = after,
        }
    }
    found
}

struct Parser<'a> {
    formula: &'a str,
    chars: Vec<char>,
    at: usize,
    values: &'a BTreeMap<String, f64>,
}

impl Parser<'_> {
    fn only_arithmetic(&self) -> String {
        format!("la fórmula «{}» solo puede usar números, {{variables}}, + - * / ** y paréntesis", self.formula)
    }

    fn skip_spaces(&mut self) {
        while self.chars.get(self.at).is_some_and(|c| c.is_whitespace()) {
            self.at += 1;
        }
    }

    fn eat(&mut self, text: &str) -> bool {
        self.skip_spaces();
        let wanted: Vec<char> = text.chars().collect();
        if self.chars[self.at..].starts_with(&wanted) {
            self.at += wanted.len();
            true
        } else {
            false
        }
    }

    fn expression(&mut self) -> Result<f64, String> {
        let mut left = self.term()?;
        loop {
            if self.eat("+") {
                left += self.term()?;
            } else if self.eat("-") {
                left -= self.term()?;
            } else {
                return Ok(left);
            }
        }
    }

    fn term(&mut self) -> Result<f64, String> {
        let mut left = self.unary()?;
        loop {
            self.skip_spaces();
            if self.chars[self.at..].starts_with(&['*', '*']) {
                return Ok(left);
            }
            if self.eat("*") {
                left *= self.unary()?;
            } else if self.eat("/") {
                let right = self.unary()?;
                if right == 0.0 {
                    return Err(format!("la fórmula «{}» divide entre cero con {:?}", self.formula, self.values));
                }
                left /= right;
            } else {
                return Ok(left);
            }
        }
    }

    fn unary(&mut self) -> Result<f64, String> {
        if self.eat("-") {
            return Ok(-self.unary()?);
        }
        if self.eat("+") {
            return self.unary();
        }
        let base = self.atom()?;
        if self.eat("**") {
            return Ok(base.powf(self.unary()?));
        }
        Ok(base)
    }

    fn atom(&mut self) -> Result<f64, String> {
        self.skip_spaces();
        if self.eat("(") {
            let inside = self.expression()?;
            return if self.eat(")") { Ok(inside) } else { Err(format!("la fórmula «{}» no es válida", self.formula)) };
        }
        if self.eat("{") {
            let start = self.at;
            while self.chars.get(self.at).is_some_and(|c| *c != '}') {
                self.at += 1;
            }
            let name: String = self.chars[start..self.at].iter().collect();
            if !self.eat("}") {
                return Err(format!("la fórmula «{}» no es válida", self.formula));
            }
            return self
                .values
                .get(&name)
                .copied()
                .ok_or_else(|| format!("la fórmula «{}» usa {{{name}}} sin valor", self.formula));
        }
        let start = self.at;
        while self.chars.get(self.at).is_some_and(|c| c.is_ascii_digit() || *c == '.') {
            self.at += 1;
        }
        let digits: String = self.chars[start..self.at].iter().collect();
        if digits.is_empty() {
            return Err(self.only_arithmetic());
        }
        digits.parse().map_err(|_| format!("la fórmula «{}» no es válida", self.formula))
    }
}

/// Evaluate `{a} * {b} + 2` with numbers, `{variables}`, `+ - * / **` and parentheses only.
pub fn evaluate(formula: &str, values: &BTreeMap<String, f64>) -> Result<f64, String> {
    let mut parser = Parser { formula, chars: formula.chars().collect(), at: 0, values };
    let result = parser.expression()?;
    parser.skip_spaces();
    if parser.at != parser.chars.len() {
        return Err(parser.only_arithmetic());
    }
    if !result.is_finite() {
        return Err(format!("la fórmula «{formula}» da un número demasiado grande con {values:?}"));
    }
    Ok(result)
}

struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

/// `items` reproducible sets of values: one per variable, inside [min, max], with `decimals` decimals.
/// The same `seed` always gives the same numbers.
pub fn datasets(variables: &[Variable], decimals: u8, items: u32, seed: u32) -> Vec<BTreeMap<String, f64>> {
    let mut rng = SplitMix64(u64::from(seed));
    let scale = 10f64.powi(i32::from(decimals));
    (0..items)
        .map(|_| {
            variables
                .iter()
                .map(|v| {
                    // Grid points inside [min, max]; none when the bounds fall between two points: then the nearest one.
                    let low = (v.min * scale - 1e-9).ceil() as i64;
                    let high = (v.max * scale + 1e-9).floor() as i64;
                    let (low, high) = if low <= high { (low, high) } else { let nearest = (v.min * scale).round() as i64; (nearest, nearest) };
                    let span = (high - low + 1) as u64;
                    ((v.name.clone()), (low + (rng.next() % span) as i64) as f64 / scale)
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(pairs: &[(&str, f64)]) -> BTreeMap<String, f64> {
        pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    #[test]
    fn should_evaluate_arithmetic_with_wildcards() {
        let result = evaluate("{a} * {b} + 2 ** 2 / (1 + 1)", &values(&[("a", 3.0), ("b", 4.0)])).unwrap();
        assert_eq!(result, 14.0);
    }

    #[test]
    fn should_follow_python_precedence_for_power_and_unary_minus() {
        assert_eq!(evaluate("-2 ** 2", &values(&[])).unwrap(), -4.0);
        assert_eq!(evaluate("2 ** 3 ** 2", &values(&[])).unwrap(), 512.0);
        assert_eq!(evaluate("2 ** -1", &values(&[])).unwrap(), 0.5);
    }

    #[test]
    fn should_reject_function_calls_and_names() {
        for formula in ["__import__('os')", "abs({a})", "{a} + x"] {
            assert!(evaluate(formula, &values(&[("a", 1.0)])).is_err(), "{formula}");
        }
    }

    #[test]
    fn should_fail_when_dividing_by_zero() {
        let error = evaluate("1 / {a}", &values(&[("a", 0.0)])).unwrap_err();
        assert!(error.contains("divide entre cero"), "{error}");
    }

    #[test]
    fn should_fail_when_a_wildcard_has_no_value() {
        assert!(evaluate("{a} + {b}", &values(&[("a", 1.0)])).is_err());
    }

    #[test]
    fn should_find_wildcards() {
        let found = wildcards("{a} y {precio} y {a}");
        assert_eq!(found, BTreeSet::from(["a".to_string(), "precio".to_string()]));
    }

    fn vars(name: &str, min: f64, max: f64) -> Vec<Variable> {
        vec![Variable { name: name.into(), min, max }]
    }

    #[test]
    fn should_generate_same_datasets_when_seed_repeats() {
        let v = vars("a", 1.0, 10.0);
        assert_eq!(datasets(&v, 1, 5, 7), datasets(&v, 1, 5, 7));
        assert_ne!(datasets(&v, 1, 5, 7), datasets(&v, 1, 5, 8));
    }

    #[test]
    fn should_keep_values_inside_range_and_decimals() {
        for set in datasets(&vars("a", 2.0, 3.0), 1, 50, 1) {
            let a = set["a"];
            assert!((2.0..=3.0).contains(&a), "{a}");
            assert!(((a * 10.0).round() - a * 10.0).abs() < 1e-9, "{a}");
        }
    }

    #[test]
    fn should_keep_values_inside_range_when_bounds_are_off_the_grid() {
        for set in datasets(&vars("a", 1.04, 2.06), 1, 200, 3) {
            let a = set["a"];
            assert!((1.04..=2.06).contains(&a), "{a}");
        }
    }

    #[test]
    fn should_give_one_dataset_when_min_equals_max() {
        let sets = datasets(&vars("a", 4.0, 4.0), 0, 3, 9);
        assert_eq!(sets.len(), 3);
        assert!(sets.iter().all(|s| s["a"] == 4.0));
    }
}
