// SPDX-License-Identifier: GPL-3.0-or-later
//! The `algebra` capability evaluator (M3-19, RULE-INPUT-002): a tiny, total,
//! panic-free recursive-descent parser/evaluator for `+ - * /` and parentheses over
//! decimal numbers (`,` or `.` decimal separator, as typed in the RO locale).
//! Returns `None` for anything it does not understand — a field that is plain text
//! must never error or panic.

/// Evaluate an arithmetic expression; `None` if `text` is not a pure expression.
pub fn eval(text: &str) -> Option<f64> {
    let mut p = Parser {
        chars: text.chars().collect(),
        pos: 0,
    };
    p.skip_ws();
    let v = p.expr()?;
    p.skip_ws();
    if p.pos == p.chars.len() {
        Some(v)
    } else {
        None
    }
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn skip_ws(&mut self) {
        while self.pos < self.chars.len() && self.chars[self.pos].is_whitespace() {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn expr(&mut self) -> Option<f64> {
        let mut v = self.term()?;
        loop {
            self.skip_ws();
            match self.peek() {
                Some('+') => {
                    self.pos += 1;
                    v += self.term()?;
                }
                Some('-') => {
                    self.pos += 1;
                    v -= self.term()?;
                }
                _ => return Some(v),
            }
        }
    }

    fn term(&mut self) -> Option<f64> {
        let mut v = self.factor()?;
        loop {
            self.skip_ws();
            match self.peek() {
                Some('*') => {
                    self.pos += 1;
                    v *= self.factor()?;
                }
                Some('/') => {
                    self.pos += 1;
                    let d = self.factor()?;
                    if d == 0.0 {
                        return None; // division by zero is not a value
                    }
                    v /= d;
                }
                _ => return Some(v),
            }
        }
    }

    fn factor(&mut self) -> Option<f64> {
        self.skip_ws();
        match self.peek() {
            Some('(') => {
                self.pos += 1;
                let v = self.expr()?;
                self.skip_ws();
                if self.peek() == Some(')') {
                    self.pos += 1;
                    Some(v)
                } else {
                    None
                }
            }
            Some('-') => {
                self.pos += 1;
                Some(-self.factor()?)
            }
            Some(c) if c.is_ascii_digit() || c == '.' || c == ',' => self.number(),
            _ => None,
        }
    }

    fn number(&mut self) -> Option<f64> {
        let start = self.pos;
        let mut seen_sep = false;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() {
                self.pos += 1;
            } else if (c == '.' || c == ',') && !seen_sep {
                seen_sep = true;
                self.pos += 1;
            } else {
                break;
            }
        }
        let raw: String = self.chars[start..self.pos].iter().collect();
        let normalized = raw.replace(',', ".");
        normalized.parse::<f64>().ok().filter(|v| v.is_finite())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_operations() {
        assert_eq!(eval("1+2"), Some(3.0));
        assert_eq!(eval("7-10"), Some(-3.0));
        assert_eq!(eval("3*4"), Some(12.0));
        assert_eq!(eval("10/4"), Some(2.5));
        assert_eq!(eval("(1+2)*3"), Some(9.0));
        assert_eq!(eval("-5+2"), Some(-3.0));
        assert_eq!(eval("142,50 + 7,50"), Some(150.0));
    }

    #[test]
    fn rejects_non_expressions() {
        assert_eq!(eval("hello"), None);
        assert_eq!(eval(""), None);
        assert_eq!(eval("1+"), None);
        assert_eq!(eval("1/0"), None);
        assert_eq!(eval("(1+2"), None);
        assert_eq!(eval("12,50 RON"), None);
    }

    #[test]
    fn proptest_roundtrip() {
        use proptest::prelude::*;
        proptest!(|(a: f64, b: f64)| {
            let expr = format!("{a} + {b}");
            if let Some(v) = eval(&expr) {
                prop_assert!((v - (a + b)).abs() < 1e-6 * (a + b).abs().max(1.0));
            }
        });
    }
}
