use std::io::{self, Write};

/// Shows a prompt and reads one trimmed line.
/// Returns None if the user types "q" or input ends.
fn prompt(message: &str) -> Option<String> {
    print!("{message}: ");
    io::stdout().flush().expect("Failed to flush stdout");

    let mut input = String::new();
    let bytes = io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let input = input.trim();

    if bytes == 0 || input.eq_ignore_ascii_case("q") {
        None
    } else {
        Some(input.to_string())
    }
}

/// Keeps asking until the user enters a finite number.
fn read_number(message: &str) -> Option<f64> {
    loop {
        match prompt(message)?.parse::<f64>() {
            Ok(n) if n.is_finite() => return Some(n),
            _ => println!("That's not a valid number. Try again."),
        }
    }
}

/// Keeps asking until the user enters a supported operator.
fn read_operator() -> Option<char> {
    loop {
        match prompt("Operator (+, -, *, /)")?.as_str() {
            "+" => return Some('+'),
            "-" => return Some('-'),
            "*" => return Some('*'),
            "/" => return Some('/'),
            _ => println!("Unknown operator. Try again."),
        }
    }
}

/// Pure calculation logic, kept separate from input and output.
fn calculate(a: f64, operator: char, b: f64) -> Result<f64, &'static str> {
    let result = match operator {
        '+' => a + b,
        '-' => a - b,
        '*' => a * b,
        '/' if b == 0.0 => return Err("Cannot divide by zero."),
        '/' => a / b,
        _ => return Err("Invalid operator."),
    };

    if result.is_finite() {
        Ok(result)
    } else {
        Err("Result is too large.")
    }
}

/// One full calculation. Returns None when the user wants to quit.
fn run_once() -> Option<()> {
    let a = read_number("First number")?;
    let operator = read_operator()?;
    let b = read_number("Second number")?;

    match calculate(a, operator, b) {
        Ok(result) => println!("{a} {operator} {b} = {result}\n"),
        Err(e) => println!("Error: {e}\n"),
    }
    Some(())
}

fn main() {
    println!("--- Rust Match Calculator ---");
    println!("Type 'q' at any prompt to quit.\n");

    while run_once().is_some() {}

    println!("Goodbye!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_operations() {
        assert_eq!(calculate(6.0, '+', 3.0), Ok(9.0));
        assert_eq!(calculate(6.0, '-', 3.0), Ok(3.0));
        assert_eq!(calculate(6.0, '*', 3.0), Ok(18.0));
        assert_eq!(calculate(6.0, '/', 3.0), Ok(2.0));
    }

    #[test]
    fn errors() {
        assert!(calculate(1.0, '/', 0.0).is_err());
        assert!(calculate(1.0, '%', 2.0).is_err());
        assert!(calculate(f64::MAX, '*', 2.0).is_err());
    }
}
