use std::io::{self, BufRead, Write};

fn main() -> io::Result<()> {
    println!("=== Multivision: Multiply & Divide ===");
    println!("Enter two numbers separated by a space, or 'q' to quit.");

    let mut lines = io::stdin().lock().lines();

    loop {
        print!("\n> ");
        io::stdout().flush()?;

        let Some(line) = lines.next().transpose()? else {
            break;
        };
        let input = line.trim();

        if input.eq_ignore_ascii_case("q") || input.eq_ignore_ascii_case("quit") {
            break;
        }

        match parse_pair(input) {
            Some((a, b)) => print_results(a, b),
            None => println!("Please enter two valid numbers, e.g. 12 4"),
        }
    }

    println!("\nGoodbye!");
    Ok(())
}

fn parse_pair(input: &str) -> Option<(f64, f64)> {
    let mut numbers = input
        .split_whitespace()
        .map(|s| s.parse::<f64>().ok().filter(|n| n.is_finite()));

    match (numbers.next(), numbers.next(), numbers.next()) {
        (Some(Some(a)), Some(Some(b)), None) => Some((a, b)),
        _ => None,
    }
}

fn print_results(a: f64, b: f64) {
    let product = describe(a * b, a == 0.0 || b == 0.0);
    let quotient = if b == 0.0 {
        "undefined (division by zero)".to_string()
    } else {
        describe(a / b, a == 0.0)
    };

    let (a, b) = (fmt(a), fmt(b));
    println!("{a} * {b} = {product}");
    println!("{a} / {b} = {quotient}");
}

fn describe(n: f64, zero_expected: bool) -> String {
    if n.is_finite() && (n != 0.0 || zero_expected) {
        fmt(n)
    } else {
        "out of range".to_string()
    }
}

fn fmt(n: f64) -> String {
    if n == 0.0 {
        return "0".to_string();
    }

    let rounded = format!("{n:.11e}")
        .parse::<f64>()
        .ok()
        .filter(|r| r.is_finite())
        .unwrap_or(n);

    if (1e-6..1e15).contains(&rounded.abs()) {
        rounded.to_string()
    } else {
        format!("{rounded:e}")
    }
}
