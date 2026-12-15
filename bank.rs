use std::{fs, io::{self, Write}, time::{SystemTime, UNIX_EPOCH}};

const FILE: &str = "rustbank.dat";
const MAX: f64 = 1_000_000_000.0;

struct Tx { deposit: bool, amount: f64, balance: f64, time: u64 }

#[derive(Default)]
struct Account { balance: f64, history: Vec<Tx> }

impl Account {
    fn apply(&mut self, deposit: bool, amount: f64) -> Result<(), String> {
        if !amount.is_finite() || amount <= 0.0 {
            return Err("Invalid amount".into());
        }
        let new = if deposit { self.balance + amount } else { self.balance - amount };
        if new < 0.0 { return Err(format!("Insufficient funds: balance is {:.2}", self.balance)); }
        if new > MAX { return Err("Exceeds maximum balance".into()); }

        let time = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        self.balance = new;
        self.history.push(Tx { deposit, amount, balance: new, time });
        Ok(())
    }

    fn total(&self, deposit: bool) -> f64 {
        self.history.iter().filter(|t| t.deposit == deposit).map(|t| t.amount).sum()
    }

    fn save(&self) -> io::Result<()> {
        let mut out = format!("BALANCE|{}\n", self.balance);
        for t in &self.history {
            out += &format!("{}|{}|{}|{}\n", t.deposit as u8, t.amount, t.balance, t.time);
        }
        let tmp = format!("{FILE}.tmp");
        fs::write(&tmp, out)?;
        fs::rename(tmp, FILE) // replace old file only after the temp file is written
    }

    fn load() -> Self {
        let Ok(data) = fs::read_to_string(FILE) else { return Self::default() };
        let mut acc = Self::default();
        for line in data.lines() {
            let p: Vec<&str> = line.split('|').collect();
            match p[..] {
                ["BALANCE", b] => acc.balance = b.parse().unwrap_or(0.0),
                [k, a, b, t] => {
                    if let (Ok(amount), Ok(balance), Ok(time)) = (a.parse(), b.parse(), t.parse()) {
                        acc.history.push(Tx { deposit: k == "1", amount, balance, time });
                    }
                }
                _ => {}
            }
        }
        acc
    }
}

fn ask(msg: &str) -> Option<String> {
    print!("{msg}");
    io::stdout().flush().ok()?;
    let mut s = String::new();
    (io::stdin().read_line(&mut s).ok()? > 0).then(|| s.trim().to_string())
}

fn main() {
    let mut acc = Account::load();

    loop {
        println!("\n=== RUSTBANK === Balance: ₹{:.2}", acc.balance);
        println!("1) Deposit  2) Withdraw  3) Stats  4) History  5) Exit");
        let Some(choice) = ask("Choice: ") else { break };

        match choice.as_str() {
            "1" | "2" => {
                let Some(input) = ask("Amount: ₹") else { break };
                let result = input
                    .parse()
                    .map_err(|_| "Not a number".to_string())
                    .and_then(|amt| acc.apply(choice == "1", amt));

                match result {
                    Ok(()) => {
                        println!("✓ Done. New balance: ₹{:.2}", acc.balance);
                        if let Err(e) = acc.save() { println!("✗ Save failed: {e}"); }
                    }
                    Err(e) => println!("✗ {e}"),
                }
            }
            "3" => println!(
                "Deposited: ₹{:.2}\nWithdrawn: ₹{:.2}\nTransactions: {}",
                acc.total(true), acc.total(false), acc.history.len()
            ),
            "4" => {
                if acc.history.is_empty() { println!("No transactions yet."); }
                for t in acc.history.iter().rev().take(20) {
                    let kind = if t.deposit { "Deposit" } else { "Withdrawal" };
                    println!("{:>10}  {:<10} {:>12.2} {:>12.2}", t.time, kind, t.amount, t.balance);
                }
            }
            "5" => break,
            _ => println!("Enter a number from 1 to 5."),
        }
    }
}
