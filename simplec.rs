use std::io::{self, Write};
use std::str::FromStr;

#[derive(Clone, Copy)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
}

impl FromStr for Op {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "add" | "+" => Ok(Op::Add),
            "sub" | "subtract" | "-" => Ok(Op::Sub),
            "mul" | "multiply" | "*" | "x" | "×" => Ok(Op::Mul),
            "div" | "divide" | "/" | "÷" => Ok(Op::Div),
            _ => Err(format!("unknown operation '{s}'")),
        }
    }
}

impl Op {
    fn symbol(self) -> char {
        match self {
            Op::Add => '+',
            Op::Sub => '-',
            Op::Mul => '×',
            Op::Div => '÷',
        }
    }

    fn apply(self, a: f64, b: f64) -> Result<f64, String> {
        let result = match self {
            Op::Add => a + b,
            Op::Sub => a - b,
            Op::Mul => a * b,
            Op::Div if b == 0.0 => return Err("division by zero".to_string()),
            Op::Div => a / b,
        };

        if result.is_finite() {
            Ok(result)
        } else {
            Err("result is out of range".to_string())
        }
    }
}

fn parse_number(s: &str) -> Result<f64, String> {
    s.parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .ok_or_else(|| format!("'{s}' is not a valid number"))
}

fn prompt<T>(message: &str, parse: impl Fn(&str) -> Result<T, String>) -> Option<T> {
    let mut line = String::new();

    loop {
        print!("{message}");
        io::stdout().flush().ok()?;

        line.clear();
        if io::stdin().read_line(&mut line).ok()? == 0 {
            return None;
        }

        let input = line.trim();
        if input.eq_ignore_ascii_case("q") || input.eq_ignore_ascii_case("quit") {
            return None;
        }

        match parse(input) {
            Ok(value) => return Some(value),
            Err(e) => eprintln!("Error: {e}"),
        }
    }
}

fn run_once() -> Option<()> {
    let a = prompt("First number: ", parse_number)?;
    let op = prompt("Operation (+ - * /): ", str::parse::<Op>)?;
    let b = prompt("Second number: ", parse_number)?;

    match op.apply(a, b) {
        Ok(result) => println!("{a} {} {b} = {result}\n", op.symbol()),
        Err(e) => eprintln!("Error: {e}\n"),
    }

    Some(())
}

fn main() {
    println!("Calculator (type 'q' to quit)\n");
    while run_once().is_some() {}
    println!("\nGoodbye!");
}
