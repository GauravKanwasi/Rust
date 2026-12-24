use std::io::{self, Write};

fn main() {
    println!("=== Multivision: Multiply & Divide ===");
    println!("Type 'q' at any prompt to quit.\n");

    while run_once().is_some() {
        println!();
    }

    println!("\nGoodbye!");
}

fn run_once() -> Option<()> {
    let a = read_number("Enter first number:")?;
    let b = read_number("Enter second number:")?;

    println!("\n{} * {} = {}", fmt(a), fmt(b), describe(a * b));

    let quotient = if b == 0.0 {
        "undefined (division by zero)".to_string()
    } else {
        describe(a / b)
    };
    println!("{} / {} = {}", fmt(a), fmt(b), quotient);

    ask_yes_no("\nRun again? (y/n):")?.then_some(())
}

fn prompt_line(prompt: &str) -> Option<String> {
    print!("{prompt} ");
    io::stdout().flush().ok();

    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(0) => None,
        Ok(_) => {
            let input = input.trim().to_lowercase();
            (input != "q" && input != "quit").then_some(input)
        }
        Err(e) => {
            eprintln!("Error reading input: {e}");
            None
        }
    }
}

fn read_number(prompt: &str) -> Option<f64> {
    loop {
        let input = prompt_line(prompt)?;
        match input.parse::<f64>() {
            Ok(value) if value.is_finite() => return Some(value),
            _ => println!("Invalid number: \"{input}\". Try again."),
        }
    }
}

fn ask_yes_no(prompt: &str) -> Option<bool> {
    loop {
        match prompt_line(prompt)?.as_str() {
            "y" | "yes" => return Some(true),
            "n" | "no" => return Some(false),
            _ => println!("Please enter 'y' or 'n'."),
        }
    }
}

fn describe(n: f64) -> String {
    if n.is_finite() {
        fmt(n)
    } else {
        "out of range".to_string()
    }
}

fn fmt(n: f64) -> String {
    if n == 0.0 {
        return "0".to_string();
    }

    let rounded: f64 = format!("{n:.11e}").parse().unwrap_or(n);

    if (1e-6..1e15).contains(&rounded.abs()) {
        rounded.to_string()
    } else {
        format!("{rounded:e}")
    }
}
