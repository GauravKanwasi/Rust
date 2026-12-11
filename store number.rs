use std::fmt::Display;
use std::io::{self, Write};

const LABEL_WIDTH: usize = 12;
const VALUE_WIDTH: usize = 40;
const INNER_WIDTH: usize = LABEL_WIDTH + VALUE_WIDTH + 5;

fn read_number() -> Option<i64> {
    loop {
        print!("Enter a number (or 'quit' to exit): ");
        io::stdout().flush().ok()?;

        let mut input = String::new();
        if io::stdin().read_line(&mut input).ok()? == 0 {
            return None;
        }

        let input = input.trim();
        if ["quit", "exit", "q"]
            .iter()
            .any(|cmd| input.eq_ignore_ascii_case(cmd))
        {
            return None;
        }

        match input.parse::<i64>() {
            Ok(number) => return Some(number),
            Err(_) => println!("Invalid input. Please enter a valid 64-bit integer.\n"),
        }
    }
}

fn mul_mod(a: u64, b: u64, modulus: u64) -> u64 {
    ((a as u128 * b as u128) % modulus as u128) as u64
}

fn pow_mod(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    let mut result = 1;
    base %= modulus;
    while exp > 0 {
        if exp & 1 == 1 {
            result = mul_mod(result, base, modulus);
        }
        base = mul_mod(base, base, modulus);
        exp >>= 1;
    }
    result
}

fn is_prime(n: u64) -> bool {
    const BASES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];

    if n < 2 {
        return false;
    }
    for &p in &BASES {
        if n == p {
            return true;
        }
        if n % p == 0 {
            return false;
        }
    }

    let s = (n - 1).trailing_zeros();
    let d = (n - 1) >> s;

    'witness: for &a in &BASES {
        let mut x = pow_mod(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = mul_mod(x, x, n);
            if x == n - 1 {
                continue 'witness;
            }
        }
        return false;
    }
    true
}

fn yes_no(condition: bool) -> &'static str {
    if condition { "Yes" } else { "No" }
}

fn row(label: &str, value: impl Display) {
    println!(
        "│ {:<lw$} : {:>vw$} │",
        label,
        value,
        lw = LABEL_WIDTH,
        vw = VALUE_WIDTH
    );
}

fn display_number(number: i64) {
    let wide = number as i128;
    let sign = match number.signum() {
        1 => "Positive",
        -1 => "Negative",
        _ => "Zero",
    };

    println!("\n┌{}┐", "─".repeat(INNER_WIDTH));
    println!("│{:^width$}│", "NUMBER ANALYZER", width = INNER_WIDTH);
    println!("├{}┤", "─".repeat(INNER_WIDTH));

    row("Number", number);
    row("Absolute", number.unsigned_abs());
    row("Squared", wide * wide);
    row("Cubed", wide * wide * wide);
    row("Doubled", wide * 2);
    row("Digits", number.unsigned_abs().to_string().len());
    row("Hex", format!("{:#x}", number));
    row("Sign", sign);
    row("Even", yes_no(number % 2 == 0));
    row("Prime", yes_no(is_prime(number.unsigned_abs()) && number > 0));

    println!("└{}┘\n", "─".repeat(INNER_WIDTH));
}

fn main() {
    println!("Welcome to Rust Number Analyzer!");
    println!("Type 'quit' whenever you want to exit.\n");

    while let Some(number) = read_number() {
        display_number(number);
    }

    println!("\nGoodbye!");
}
