
use std::io::{self, Write};

fn read_number() -> Option<i64> {
    let mut input = String::new();

    print!("Enter a number (or 'quit' to exit): ");
    io::stdout().flush().ok()?;
    io::stdin().read_line(&mut input).ok()?;

    let input = input.trim();

    if input.eq_ignore_ascii_case("quit") {
        return None;
    }

    match input.parse::<i64>() {
        Ok(number) => Some(number),
        Err(_) => {
            println!("Invalid input. Please enter a valid integer.\n");
            read_number()
        }
    }
}

fn display_number(number: i64) {
    println!("\n┌──────────────────────────────────┐");
    println!("│          NUMBER ANALYZER         │");
    println!("├──────────────────────────────────┤");
    println!("│ Number      : {:>20} │", number);

    match number.checked_mul(number) {
        Some(value) => println!("│ Squared     : {:>20} │", value),
        None => println!("│ Squared     : {:>20} │", "Overflow"),
    }

    match number.checked_mul(2) {
        Some(value) => println!("│ Doubled     : {:>20} │", value),
        None => println!("│ Doubled     : {:>20} │", "Overflow"),
    }

    println!("│ Even        : {:>20} │", if number % 2 == 0 { "Yes" } else { "No" });
    println!("│ Positive    : {:>20} │", if number > 0 { "Yes" } else { "No" });
    println!("│ Negative    : {:>20} │", if number < 0 { "Yes" } else { "No" });
    println!("│ Zero        : {:>20} │", if number == 0 { "Yes" } else { "No" });
    println!("└──────────────────────────────────┘\n");
}

fn main() {
    println!("Welcome to Rust Number Analyzer!");
    println!("Type 'quit' whenever you want to exit.\n");

    while let Some(number) = read_number() {
        display_number(number);
    }

    println!("\nGoodbye!");
}
