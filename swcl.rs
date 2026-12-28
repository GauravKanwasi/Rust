use std::fmt;
use std::io::{self, BufRead, Write};

/// Limits recursion so that input like `((((((...` cannot overflow the stack.
const MAX_DEPTH: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Token {
    Number(f64),
    Ans,
    Op(char),
    Open,
    Close,
}

#[derive(Debug, PartialEq)]
enum CalcError {
    BadFormat,
    BadNumber(String),
    UnknownInput(String),
    NoPreviousResult,
    DivideByZero,
    NotFinite,
    TooDeep,
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadFormat => write!(f, "Incomplete or malformed expression."),
            Self::BadNumber(s) => write!(f, "`{s}` is not a valid number."),
            Self::UnknownInput(s) => write!(f, "`{s}` is not recognized."),
            Self::NoPreviousResult => write!(f, "There is no previous result yet."),
            Self::DivideByZero => write!(f, "Cannot divide by zero."),
            Self::NotFinite => write!(f, "Result is not a finite number."),
            Self::TooDeep => write!(f, "Expression is nested too deeply."),
        }
    }
}

impl std::error::Error for CalcError {}

fn tokenize(input: &str) -> Result<Vec<Token>, CalcError> {
    let mut tokens = Vec::new();
    let mut rest = input.trim_start();

    while let Some(c) = rest.chars().next() {
        let (token, len) = match c {
            '+' | '-' | '*' | '/' | '%' | '^' => (Token::Op(c), 1),
            '(' => (Token::Open, 1),
            ')' => (Token::Close, 1),
            '0'..='9' | '.' => lex_number(rest)?,
            _ if c.is_alphabetic() => {
                let len = rest.find(|c: char| !c.is_alphabetic()).unwrap_or(rest.len());
                match &rest[..len] {
                    "ans" => (Token::Ans, len),
                    word => return Err(CalcError::UnknownInput(word.to_string())),
                }
            }
            _ => return Err(CalcError::UnknownInput(c.to_string())),
        };
        tokens.push(token);
        rest = rest[len..].trim_start();
    }

    Ok(tokens)
}

/// Reads a number such as `12`, `.5` or `1.5e-3` from the start of `s`.
fn lex_number(s: &str) -> Result<(Token, usize), CalcError> {
    let bytes = s.as_bytes();
    let digits_from = |mut i: usize| {
        while bytes.get(i).is_some_and(|b| b.is_ascii_digit() || *b == b'.') {
            i += 1;
        }
        i
    };

    let mut end = digits_from(0);
    if matches!(bytes.get(end), Some(b'e' | b'E')) {
        let sign = usize::from(matches!(bytes.get(end + 1), Some(b'+' | b'-')));
        end = digits_from(end + 1 + sign);
    }

    let text = &s[..end];
    text.parse()
        .ok()
        .filter(|n: &f64| n.is_finite())
        .map(|n| (Token::Number(n), end))
        .ok_or_else(|| CalcError::BadNumber(text.to_string()))
}

/// Returns (left power, right power). Higher binds tighter.
fn binding_power(op: char) -> (u8, u8) {
    match op {
        '+' | '-' => (1, 2),
        '*' | '/' | '%' => (3, 4),
        _ => (7, 6), // `^` is right-associative
    }
}

fn apply(op: char, a: f64, b: f64) -> Result<f64, CalcError> {
    let result = match op {
        '/' | '%' if b == 0.0 => return Err(CalcError::DivideByZero),
        '+' => a + b,
        '-' => a - b,
        '*' => a * b,
        '/' => a / b,
        '%' => a % b,
        '^' => a.powf(b),
        _ => return Err(CalcError::UnknownInput(op.to_string())),
    };

    result.is_finite().then_some(result).ok_or(CalcError::NotFinite)
}

struct Parser {
    tokens: std::vec::IntoIter<Token>,
    peeked: Option<Token>,
    previous: Option<f64>,
}

impl Parser {
    fn new(tokens: Vec<Token>, previous: Option<f64>) -> Self {
        let mut tokens = tokens.into_iter();
        let peeked = tokens.next();
        Self { tokens, peeked, previous }
    }

    fn advance(&mut self) -> Option<Token> {
        std::mem::replace(&mut self.peeked, self.tokens.next())
    }

    fn previous(&self) -> Result<f64, CalcError> {
        self.previous.ok_or(CalcError::NoPreviousResult)
    }

    /// Precedence climbing. `start` is an already known left-hand value.
    fn expression(&mut self, start: Option<f64>, min: u8, depth: usize) -> Result<f64, CalcError> {
        let mut left = match start {
            Some(value) => value,
            None => self.operand(depth)?,
        };

        while let Some(Token::Op(op)) = self.peeked {
            let (left_power, right_power) = binding_power(op);
            if left_power < min {
                break;
            }
            self.advance();
            let right = self.expression(None, right_power, depth + 1)?;
            left = apply(op, left, right)?;
        }

        Ok(left)
    }

    fn operand(&mut self, depth: usize) -> Result<f64, CalcError> {
        if depth > MAX_DEPTH {
            return Err(CalcError::TooDeep);
        }

        match self.advance() {
            Some(Token::Number(n)) => Ok(n),
            Some(Token::Ans) => self.previous(),
            // Unary signs bind looser than `^`, so -2^2 is -4.
            Some(Token::Op('-')) => Ok(-self.expression(None, 5, depth + 1)?),
            Some(Token::Op('+')) => self.expression(None, 5, depth + 1),
            Some(Token::Open) => {
                let value = self.expression(None, 0, depth + 1)?;
                match self.advance() {
                    Some(Token::Close) => Ok(value),
                    _ => Err(CalcError::BadFormat),
                }
            }
            _ => Err(CalcError::BadFormat),
        }
    }
}

fn evaluate(line: &str, previous: Option<f64>) -> Result<f64, CalcError> {
    let line = line.trim();
    let tokens = tokenize(line)?;

    // `* 7` continues from the last result. For minus, a space is required
    // (`- 7`), so that `-7 * 2` still means negative seven times two.
    let continues = match tokens.first() {
        Some(Token::Op('-')) => line[1..].starts_with(char::is_whitespace),
        Some(Token::Op(_)) => true,
        _ => false,
    };

    let mut parser = Parser::new(tokens, previous);
    let start = if continues { Some(parser.previous()?) } else { None };
    let result = parser.expression(start, 0, 0)?;

    match parser.peeked {
        None => Ok(result),
        Some(_) => Err(CalcError::BadFormat),
    }
}

fn main() -> io::Result<()> {
    println!("--- Rust Calculator ---");
    println!("Examples: `2 + 3 * 4`, `(1+2)^2`, `* 7`, `ans / 2`");
    println!("Type `c` to clear, `q` to quit.\n");

    let mut lines = io::stdin().lock().lines();
    let mut previous = None;

    loop {
        print!("> ");
        io::stdout().flush()?;

        let Some(line) = lines.next() else { break };

        match line?.trim() {
            "q" | "Q" => break,
            "c" | "C" => previous = None,
            "" => {}
            input => match evaluate(input, previous) {
                Ok(result) => {
                    println!("= {result}");
                    previous = Some(result);
                }
                Err(e) => println!("Error: {e}"),
            },
        }
    }

    println!("Goodbye!");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operations() {
        for (input, expected) in [
            ("6 + 3", 9.0),
            ("6-3", 3.0),
            ("7 % 3", 1.0),
            ("2 + 3 * 4", 14.0),
            ("(2 + 3) * 4", 20.0),
            ("10 - 3 - 2", 5.0),
            ("2 ^ 3 ^ 2", 512.0),
            ("-2 ^ 2", -4.0),
            ("2 ^ -1", 0.5),
            ("-7 * 2", -14.0),
            ("1.5e3 + .5", 1500.5),
        ] {
            assert_eq!(evaluate(input, None), Ok(expected), "{input}");
        }
    }

    #[test]
    fn previous_result() {
        assert_eq!(evaluate("+ 1", Some(4.0)), Ok(5.0));
        assert_eq!(evaluate("- 1", Some(4.0)), Ok(3.0));
        assert_eq!(evaluate("-1", Some(4.0)), Ok(-1.0));
        assert_eq!(evaluate("* 2 + 1", Some(4.0)), Ok(9.0));
        assert_eq!(evaluate("ans * ans", Some(4.0)), Ok(16.0));
    }

    #[test]
    fn errors() {
        assert_eq!(evaluate("1 / 0", None), Err(CalcError::DivideByZero));
        assert_eq!(evaluate("+ 1", None), Err(CalcError::NoPreviousResult));
        assert_eq!(evaluate("10 ^ 1000", None), Err(CalcError::NotFinite));
        assert_eq!(evaluate("1.2.3", None), Err(CalcError::BadNumber("1.2.3".into())));
        for input in ["1 +", "(1", "1)", "1 2", "2(3)"] {
            assert_eq!(evaluate(input, None), Err(CalcError::BadFormat), "{input}");
        }
        assert_eq!(evaluate(&"(".repeat(100_000), None), Err(CalcError::TooDeep));
    }
}
