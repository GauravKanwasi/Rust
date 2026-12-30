use std::fmt;
use std::io::{self, BufRead, Write};

/// Limits recursion so that input like `((((((...` cannot overflow the stack.
const MAX_DEPTH: usize = 100;

const HELP: &str = "\
Operators:  + - * / % ^ and parentheses
Functions:  sqrt abs ln log (base 10) sin cos tan (radians) floor ceil round
Values:     pi, e, ans (previous result)
Shortcuts:  `* 7` or `- 7` continues from the previous result
Commands:   h = help, c = clear, q = quit";

#[derive(Debug, Clone, Copy, PartialEq)]
enum Func {
    Sqrt,
    Abs,
    Ln,
    Log,
    Sin,
    Cos,
    Tan,
    Floor,
    Ceil,
    Round,
}

impl Func {
    fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "sqrt" => Self::Sqrt,
            "abs" => Self::Abs,
            "ln" => Self::Ln,
            "log" => Self::Log,
            "sin" => Self::Sin,
            "cos" => Self::Cos,
            "tan" => Self::Tan,
            "floor" => Self::Floor,
            "ceil" => Self::Ceil,
            "round" => Self::Round,
            _ => return None,
        })
    }

    fn apply(self, x: f64) -> Result<f64, CalcError> {
        // Floating-point noise from trig functions is treated as zero.
        let noise = x.abs() * f64::EPSILON;
        let snap = |y: f64| if y.abs() <= noise { 0.0 } else { y };

        finite(match self {
            Self::Sqrt => x.sqrt(),
            Self::Abs => x.abs(),
            Self::Ln => x.ln(),
            Self::Log => x.log10(),
            Self::Sin => snap(x.sin()),
            Self::Cos => snap(x.cos()),
            // tan is undefined where cos is zero, such as at pi/2.
            Self::Tan if snap(x.cos()) == 0.0 && x != 0.0 => return Err(CalcError::NotFinite),
            Self::Tan => snap(x.tan()),
            Self::Floor => x.floor(),
            Self::Ceil => x.ceil(),
            Self::Round => x.round(),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Token {
    Number(f64),
    Ans,
    Func(Func),
    Op(char),
    Open,
    Close,
}

#[derive(Debug, PartialEq)]
enum CalcError {
    BadFormat,
    UnclosedParen,
    MissingParen,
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
            Self::UnclosedParen => write!(f, "Missing `)`."),
            Self::MissingParen => write!(f, "Functions need parentheses, like `sqrt(9)`."),
            Self::BadNumber(s) => write!(f, "`{s}` is not a valid number."),
            Self::UnknownInput(s) => write!(f, "`{s}` is not recognized. Type `h` for help."),
            Self::NoPreviousResult => write!(f, "There is no previous result yet."),
            Self::DivideByZero => write!(f, "Cannot divide by zero."),
            Self::NotFinite => write!(f, "Result is undefined or too large."),
            Self::TooDeep => write!(f, "Expression is nested too deeply."),
        }
    }
}

impl std::error::Error for CalcError {}

fn finite(x: f64) -> Result<f64, CalcError> {
    x.is_finite().then_some(x).ok_or(CalcError::NotFinite)
}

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
                let word = &rest[..len];
                let token = match word.to_ascii_lowercase().as_str() {
                    "ans" => Token::Ans,
                    "pi" => Token::Number(std::f64::consts::PI),
                    "e" => Token::Number(std::f64::consts::E),
                    name => Func::from_name(name)
                        .map(Token::Func)
                        .ok_or_else(|| CalcError::UnknownInput(word.to_string()))?,
                };
                (token, len)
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
    finite(match op {
        '/' | '%' if b == 0.0 => return Err(CalcError::DivideByZero),
        '+' => a + b,
        '-' => a - b,
        '*' => a * b,
        '/' => a / b,
        '%' => a % b,
        '^' => a.powf(b),
        _ => return Err(CalcError::UnknownInput(op.to_string())),
    })
}

struct Parser {
    tokens: std::iter::Peekable<std::vec::IntoIter<Token>>,
    previous: Option<f64>,
}

impl Parser {
    fn new(tokens: Vec<Token>, previous: Option<f64>) -> Self {
        Self { tokens: tokens.into_iter().peekable(), previous }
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

        while let Some(&Token::Op(op)) = self.tokens.peek() {
            let (left_power, right_power) = binding_power(op);
            if left_power < min {
                break;
            }
            self.tokens.next();
            let right = self.expression(None, right_power, depth + 1)?;
            left = apply(op, left, right)?;
        }

        Ok(left)
    }

    fn operand(&mut self, depth: usize) -> Result<f64, CalcError> {
        if depth > MAX_DEPTH {
            return Err(CalcError::TooDeep);
        }

        match self.tokens.next() {
            Some(Token::Number(n)) => Ok(n),
            Some(Token::Ans) => self.previous(),
            // Unary signs bind looser than `^`, so -2^2 is -4.
            Some(Token::Op('-')) => Ok(-self.expression(None, 5, depth + 1)?),
            Some(Token::Op('+')) => self.expression(None, 5, depth + 1),
            Some(Token::Open) => self.group(depth),
            Some(Token::Func(func)) => match self.tokens.next() {
                Some(Token::Open) => func.apply(self.group(depth)?),
                _ => Err(CalcError::MissingParen),
            },
            _ => Err(CalcError::BadFormat),
        }
    }

    /// Parses the rest of a group after its `(`.
    fn group(&mut self, depth: usize) -> Result<f64, CalcError> {
        let value = self.expression(None, 0, depth + 1)?;
        match self.tokens.next() {
            Some(Token::Close) => Ok(value),
            None => Err(CalcError::UnclosedParen),
            Some(_) => Err(CalcError::BadFormat),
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

    match parser.tokens.next() {
        None => Ok(result),
        Some(_) => Err(CalcError::BadFormat),
    }
}

/// Shows 15 significant digits, so `0.1 + 0.2` prints as `0.3`.
/// Only the display is rounded; `ans` keeps full precision.
fn format_number(x: f64) -> String {
    if x == 0.0 {
        return "0".to_string(); // also hides `-0`
    }
    let rounded: f64 = format!("{x:.14e}").parse().unwrap_or(x);
    if (1e-9..1e15).contains(&rounded.abs()) {
        rounded.to_string()
    } else {
        format!("{rounded:e}")
    }
}

fn main() -> io::Result<()> {
    println!("--- Rust Calculator ---");
    println!("{HELP}\n");

    let mut lines = io::stdin().lock().lines();
    let mut previous = None;

    loop {
        print!("> ");
        io::stdout().flush()?;

        let Some(line) = lines.next() else { break };

        match line?.trim() {
            "q" | "Q" => break,
            "h" | "H" => println!("{HELP}"),
            "c" | "C" => {
                previous = None;
                println!("Cleared.");
            }
            "" => {}
            input => match evaluate(input, previous) {
                Ok(result) => {
                    println!("= {}", format_number(result));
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
            ("sqrt(16) ^ 2", 16.0),
            ("-abs(-3)", -3.0),
            ("LOG(1000)", 3.0),
            ("floor(pi) + ceil(e)", 6.0),
            ("sin(pi)", 0.0),
            ("cos(pi / 2)", 0.0),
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
        assert_eq!(evaluate("sqrt(-1)", None), Err(CalcError::NotFinite));
        assert_eq!(evaluate("tan(pi / 2)", None), Err(CalcError::NotFinite));
        assert_eq!(evaluate("sqrt 4", None), Err(CalcError::MissingParen));
        assert_eq!(evaluate("(1", None), Err(CalcError::UnclosedParen));
        assert_eq!(evaluate("1.2.3", None), Err(CalcError::BadNumber("1.2.3".into())));
        for input in ["1 +", "1)", "1 2", "2(3)"] {
            assert_eq!(evaluate(input, None), Err(CalcError::BadFormat), "{input}");
        }
        assert_eq!(evaluate(&"(".repeat(100_000), None), Err(CalcError::TooDeep));
    }

    #[test]
    fn formatting() {
        assert_eq!(format_number(0.1 + 0.2), "0.3");
        assert_eq!(format_number(-0.0), "0");
        assert_eq!(format_number(1e300), "1e300");
    }
}
