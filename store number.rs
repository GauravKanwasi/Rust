use std::io::{self, Write};

fn is_prime(n: u64) -> bool {
    const B: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    if n < 2 || B.iter().any(|&p| n % p == 0) {
        return B.contains(&n);
    }
    let m = n as u128;
    let s = (n - 1).trailing_zeros();
    B.iter().all(|&a| {
        let (mut x, mut base, mut e) = (1, a as u128, (n - 1) >> s);
        while e > 0 {
            if e & 1 == 1 {
                x = x * base % m;
            }
            base = base * base % m;
            e >>= 1;
        }
        x == 1 || (0..s).any(|_| {
            let found = x == m - 1;
            x = x * x % m;
            found
        })
    })
}

fn display(n: i64) {
    let w = n as i128;
    let yes_no = |c: bool| if c { "Yes" } else { "No" }.to_string();
    let cube = (w * w).checked_mul(w).map_or("Too large".into(), |c| c.to_string());
    let line = "─".repeat(57);

    println!("\n┌{line}┐\n│{:^57}│\n├{line}┤", "NUMBER ANALYZER");
    for (label, value) in [
        ("Number", n.to_string()),
        ("Absolute", n.unsigned_abs().to_string()),
        ("Squared", (w * w).to_string()),
        ("Cubed", cube),
        ("Doubled", (w * 2).to_string()),
        ("Digits", n.unsigned_abs().to_string().len().to_string()),
        ("Hex", format!("{n:#x}")),
        ("Sign", ["Negative", "Zero", "Positive"][(n.signum() + 1) as usize].into()),
        ("Even", yes_no(n % 2 == 0)),
        ("Prime", yes_no(n > 0 && is_prime(n as u64))),
    ] {
        println!("│ {label:<12} : {value:>40} │");
    }
    println!("└{line}┘\n");
}

fn main() {
    println!("Welcome to Rust Number Analyzer!\nType 'quit' whenever you want to exit.\n");
    let mut lines = io::stdin().lines();

    loop {
        print!("Enter a number (or 'quit' to exit): ");
        io::stdout().flush().ok();
        let Some(Ok(input)) = lines.next() else { break };

        match input.trim() {
            s if ["quit", "exit", "q"].contains(&s.to_lowercase().as_str()) => break,
            s => match s.parse() {
                Ok(n) => display(n),
                Err(_) => println!("Invalid input. Please enter a valid 64-bit integer.\n"),
            },
        }
    }
    println!("\nGoodbye!");
}
