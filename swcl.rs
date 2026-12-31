use std::io::{self, BufRead, Write};

const MAX_DEPTH: usize = 100;
const INVALID: &str = "Invalid expression";

struct Parser<'a> {
    text: &'a [u8],
    pos: usize,
    ans: Option<f64>,
}

impl Parser<'_> {
    /// Returns the next non-space character without consuming it.
    fn peek(&mut self) -> Option<u8> {
        while self.text.get(self.pos).is_some_and(|c| c.is_ascii_whitespace()) {
            self.pos += 1;
        }
        self.text.get(self.pos).copied()
    }

    fn expression(&mut self, min: u8, depth: usize) -> Result<f64, &'static str> {
        if depth > MAX_DEPTH {
            return Err("Expression is nested too deeply");
        }
        let mut left = self.operand(depth)?;

        while let Some(op) = self.peek() {
            let (left_power, right_power) = match op {
                b'+' | b'-' => (1, 2),
                b'*' | b'/' | b'%' => (3, 4),
                b'^' => (7, 6), // right-associative
                _ => break,
            };
            if left_power < min {
                break;
            }
            self.pos += 1;
            let right = self.expression(right_power, depth + 1)?;
            if right == 0.0 && (op == b'/' || op == b'%') {
                return Err("Cannot divide by zero");
            }
            left = match op {
                b'+' => left + right,
                b'-' => left - right,
                b'*' => left * right,
                b'/' => left / right,
                b'%' => left % right,
                _ => left.powf(right),
            };
            if !left.is_finite() {
                return Err("Result is undefined or too large");
            }
        }
        Ok(left)
    }

    fn operand(&mut self, depth: usize) -> Result<f64, &'static str> {
        match self.peek() {
            Some(b'-') => {
                self.pos += 1;
                Ok(-self.expression(5, depth + 1)?)
            }
            Some(b'(') => {
                self.pos += 1;
                let value = self.expression(0, depth + 1)?;
                if self.peek() != Some(b')') {
                    return Err("Missing `)`");
                }
                self.pos += 1;
                Ok(value)
            }
            Some(b'a') if self.text[self.pos..].starts_with(b"ans") => {
                self.pos += 3;
                self.ans.ok_or("There is no previous result yet")
            }
            _ => self.number(),
        }
    }

    fn number(&mut self) -> Result<f64, &'static str> {
        let start = self.pos;
        while self.text.get(self.pos).is_some_and(|c| c.is_ascii_digit() || *c == b'.') {
            self.pos += 1;
        }
        std::str::from_utf8(&self.text[start..self.pos])
            .ok()
            .and_then(|s| s.parse().ok())
            .filter(|n: &f64| n.is_finite())
            .ok_or(INVALID)
    }
}

fn evaluate(line: &str, ans: Option<f64>) -> Result<f64, &'static str> {
    let mut parser = Parser { text: line.as_bytes(), pos: 0, ans };
    let result = parser.expression(0, 0)?;
    match parser.peek() {
        None => Ok(result),
        Some(_) => Err(INVALID),
    }
}

/// Rounds to 15 significant digits, so `0.1 + 0.2` shows as `0.3`.
fn tidy(x: f64) -> f64 {
    format!("{x:.14e}").parse().unwrap_or(x) + 0.0 // `+ 0.0` turns -0 into 0
}

fn main() -> io::Result<()> {
    println!("Calculator: + - * / % ^ ( ) ans. Type q to quit.");
    let mut lines = io::stdin().lock().lines();
    let mut ans = None;

    loop {
        print!("> ");
        io::stdout().flush()?;
        let Some(line) = lines.next() else { break };

        match line?.trim() {
            "q" => break,
            "" => {}
            input => match evaluate(input, ans) {
                Ok(result) => {
                    println!("= {}", tidy(result));
                    ans = Some(result);
                }
                Err(e) => println!("Error: {e}"),
            },
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates() {
        assert_eq!(evaluate("2 + 3 * 4", None), Ok(14.0));
        assert_eq!(evaluate("(2 + 3) * 4", None), Ok(20.0));
        assert_eq!(evaluate("2 ^ 3 ^ 2", None), Ok(512.0));
        assert_eq!(evaluate("-2 ^ 2", None), Ok(-4.0));
        assert_eq!(evaluate("ans * 2", Some(4.0)), Ok(8.0));
    }

    #[test]
    fn rejects_bad_input() {
        for input in ["1 / 0", "1 +", "1 2", "(1", "ans", "abc"] {
            assert!(evaluate(input, None).is_err(), "{input}");
        }
        assert!(evaluate(&"(".repeat(100_000), None).is_err());
    }
}
