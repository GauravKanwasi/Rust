use std::fmt;
use std::io::{self, BufRead, Write};
use std::str::FromStr;

#[derive(Debug, Clone, Copy)]
enum Operator {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Pow,
}

#[derive(Debug, PartialEq)]
enum CalcError {
    BadFormat,
    BadNumber(String),
    BadOperator(String),
    NoPreviousResult,
    DivideByZero,
    NotFinite,
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadFormat => write!(f, "Use `6 * 7`, or `* 7` to continue."),
            Self::BadNumber(s) => write!(f, "`{s}` is not a valid number."),
            Self::BadOperator(s) => write!(f, "`{s}` is not a supported operator."),
            Self::NoPreviousResult => write!(f, "There is no previous result yet."),
            Self::DivideByZero => write!(f, "Cannot divide by zero."),
            Self::NotFinite => write!(f, "Result is not a finite number."),
        }
    }
}

impl FromStr for Operator {
    type Err = CalcError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "+" => Ok(Self::Add),
            "-" => Ok(Self::Sub),
            "*" => Ok(Self::Mul),
            "/" => Ok(Self::Div),
            "%" => Ok(Self::Rem),
            "^" => Ok(Self::Pow),
            _ => Err(CalcError::BadOperator(s.to_string())),
        }
    }
}

impl Operator {
    fn apply(self, a: f64, b: f64) -> Result<f64, CalcError> {
        let result = match self {
            Self::Div | Self::Rem if b == 0.0 => return Err(CalcError::DivideByZero),
            Self::Add => a + b,
            Self::Sub => a - b,
            Self::Mul => a * b,
            Self::Div => a / b,
            Self::Rem => a % b,
            Self::Pow => a.powf(b),
        };

        if result.is_finite() {
            Ok(result)
        } else {
            Err(CalcError::NotFinite)
        }
    }
}

fn parse_number(s: &str) -> Result<f64, CalcError> {
    s.parse()
        .ok()
        .filter(|n: &f64| n.is_finite())
        .ok_or_else(|| CalcError::BadNumber(s.to_string()))
}

fn evaluate(line: &str, previous: Option<f64>) -> Result<f64, CalcError> {
    let tokens: Vec<&str> = line.split_whitespace().collect();

    let (a, op, b) = match tokens[..] {
        [a, op, b] => (parse_number(a)?, op, b),
        [op, b] => (previous.ok_or(CalcError::NoPreviousResult)?, op, b),
        _ => return Err(CalcError::BadFormat),
    };

    op.parse::<Operator>()?.apply(a, parse_number(b)?)
}

fn main() -> io::Result<()> {
    println!("--- Rust Match Calculator ---");
    println!("Examples: `6 * 7`, then `+ 8`. Type `c` to clear, `q` to quit.\n");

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
        assert_eq!(evaluate("6 + 3", None), Ok(9.0));
        assert_eq!(evaluate("6 - 3", None), Ok(3.0));
        assert_eq!(evaluate("6 * 3", None), Ok(18.0));
        assert_eq!(evaluate("6 / 3", None), Ok(2.0));
        assert_eq!(evaluate("7 % 3", None), Ok(1.0));
        assert_eq!(evaluate("2 ^ 3", None), Ok(8.0));
        assert_eq!(evaluate("+ 1", Some(4.0)), Ok(5.0));
    }

    #[test]
    fn errors() {
        assert_eq!(evaluate("1 / 0", None), Err(CalcError::DivideByZero));
        assert_eq!(evaluate("+ 1", None), Err(CalcError::NoPreviousResult));
        assert_eq!(evaluate("1", None), Err(CalcError::BadFormat));
        assert_eq!(evaluate("10 ^ 1000", None), Err(CalcError::NotFinite));
    }
}
