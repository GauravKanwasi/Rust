use std::io::{self, Write};
use std::str::FromStr;

fn prompt<T: FromStr>(msg: &str) -> T {
    let mut input = String::new();
    let mut msg = msg;
    loop {
        print!("{msg}");
        io::stdout().flush().unwrap();
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        if let Ok(value) = input.trim().parse() {
            return value;
        }
        msg = "Invalid input, try again: ";
    }
}

fn section(title: &str) {
    println!("\n--- {title} ---");
}

fn main() {
    section("Addition");
    let a: i32 = prompt("Enter first integer: ");
    let b: i32 = prompt("Enter second integer: ");
    match a.checked_add(b) {
        Some(sum) => println!("Result: {sum}"),
        None => println!("Result overflows i32"),
    }

    section("Subtraction");
    let x: f64 = prompt("Enter first number: ");
    let y: f64 = prompt("Enter second number: ");
    println!("Result: {:.2}", x - y);

    section("Multiplication");
    println!("Result: {:.2}", x * y);

    section("Division");
    if y == 0.0 {
        println!("Division by zero is not allowed");
    } else {
        println!("Result: {:.2}", x / y);
    }
}
