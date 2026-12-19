use std::{fs::{self, OpenOptions}, io::{self, Write}};

const DB: &str = "rustbank.dat";

fn ask(msg: &str) -> Option<String> {
    print!("{msg}");
    io::stdout().flush().ok()?;
    let mut s = String::new();
    (io::stdin().read_line(&mut s).ok()? > 0).then(|| s.trim().to_string())
}

fn main() {
    let mut history: Vec<i64> = fs::read_to_string(DB)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.parse().ok())
        .collect();
    let mut balance: i64 = history.iter().sum();

    loop {
        println!("\nBalance: ₹{:.2}", balance as f64 / 100.0);
        println!("1. Deposit  2. Withdraw  3. History  4. Exit");
        let Some(choice) = ask("> ") else { break };

        match choice.as_str() {
            "1" | "2" => {
                let Some(input) = ask("Amount (₹): ") else { break };
                let paise = input.parse::<f64>().map_or(0, |r| (r * 100.0).round() as i64);
                if paise <= 0 || paise > 1_000_000_000_000 {
                    println!("Invalid amount.");
                    continue;
                }
                let delta = if choice == "1" { paise } else { -paise };
                if balance + delta < 0 {
                    println!("Insufficient funds.");
                    continue;
                }
                let saved = OpenOptions::new().create(true).append(true).open(DB)
                    .and_then(|mut f| writeln!(f, "{delta}"));
                match saved {
                    Ok(()) => {
                        balance += delta;
                        history.push(delta);
                        println!("Done.");
                    }
                    Err(e) => println!("Could not save: {e}"),
                }
            }
            "3" => {
                for d in history.iter().rev().take(10) {
                    let label = if *d > 0 { "Deposit " } else { "Withdraw" };
                    println!("{label} ₹{:.2}", d.abs() as f64 / 100.0);
                }
            }
            "4" => break,
            _ => println!("Pick 1-4."),
        }
    }
}
