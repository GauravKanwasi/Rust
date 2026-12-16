
use std::{
    fs,
    io::{self, Write},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

const FILE: &str = "rustbank.dat";
const TEMP: &str = "rustbank.tmp";
const BACKUP: &str = "rustbank.bak";
const MAX_BALANCE: u64 = 100_000_000_000;

#[derive(Clone)]
struct Transaction {
    deposit: bool,
    amount: u64,
    balance: u64,
    time: u64,
}

#[derive(Clone, Default)]
struct Account {
    balance: u64,
    history: Vec<Transaction>,
}

fn money(value: u128) -> String {
    format!("₹{}.{:02}", value / 100, value % 100)
}

fn parse_amount(input: &str) -> Result<u64, String> {
    let input = input.trim();

    if input.is_empty() || input.starts_with('-') {
        return Err("Invalid amount".into());
    }

    let (whole, fraction) = input.split_once('.').unwrap_or((input, ""));

    if whole.is_empty()
        || !whole.bytes().all(|b| b.is_ascii_digit())
        || !fraction.bytes().all(|b| b.is_ascii_digit())
        || fraction.len() > 2
    {
        return Err("Enter a valid amount (e.g. 100 or 100.50)".into());
    }

    let rupees: u64 = whole.parse().map_err(|_| "Amount too large")?;

    let paise: u64 = match fraction.len() {
        0 => 0,
        1 => fraction.parse::<u64>().unwrap() * 10,
        2 => fraction.parse().map_err(|_| "Invalid amount")?,
        _ => unreachable!(),
    };

    let amount = rupees
        .checked_mul(100)
        .and_then(|v| v.checked_add(paise))
        .ok_or("Amount too large")?;

    if amount == 0 || amount > MAX_BALANCE {
        return Err("Amount must be between ₹0.01 and ₹1,000,000,000".into());
    }

    Ok(amount)
}

impl Account {
    fn apply(&mut self, deposit: bool, amount: u64) -> Result<(), String> {
        if amount == 0 {
            return Err("Invalid amount".into());
        }

        let new_balance = if deposit {
            self.balance.checked_add(amount).ok_or("Balance overflow")?
        } else {
            self.balance.checked_sub(amount).ok_or_else(|| {
                format!("Insufficient funds: balance is {}", money(self.balance as u128))
            })?
        };

        if new_balance > MAX_BALANCE {
            return Err("Maximum balance limit exceeded".into());
        }

        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| "System clock error")?
            .as_secs();

        self.balance = new_balance;

        self.history.push(Transaction {
            deposit,
            amount,
            balance: new_balance,
            time,
        });

        Ok(())
    }

    fn total(&self, deposit: bool) -> u128 {
        self.history
            .iter()
            .filter(|t| t.deposit == deposit)
            .map(|t| t.amount as u128)
            .sum()
    }

    fn save(&self) -> io::Result<()> {
        let mut data = String::from("RUSTBANK|1\n");

        for t in &self.history {
            data.push_str(&format!(
                "{}|{}|{}\n",
                if t.deposit { "D" } else { "W" },
                t.amount,
                t.time
            ));
        }

        fs::write(TEMP, data)?;

        if Path::new(FILE).exists() {
            if Path::new(BACKUP).exists() {
                fs::remove_file(BACKUP)?;
            }

            fs::rename(FILE, BACKUP)?;
        }

        if let Err(error) = fs::rename(TEMP, FILE) {
            if Path::new(BACKUP).exists() {
                let _ = fs::rename(BACKUP, FILE);
            }
            return Err(error);
        }

        if Path::new(BACKUP).exists() {
            fs::remove_file(BACKUP)?;
        }

        Ok(())
    }

    fn load() -> io::Result<Self> {
        if !Path::new(FILE).exists() && Path::new(BACKUP).exists() {
            fs::rename(BACKUP, FILE)?;
        }

        let data = match fs::read_to_string(FILE) {
            Ok(data) => data,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(e) => return Err(e),
        };

        let mut lines = data.lines();

        if lines.next() != Some("RUSTBANK|1") {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid or unsupported database format",
            ));
        }

        let mut account = Self::default();

        for (index, line) in lines.enumerate() {
            let parts: Vec<&str> = line.split('|').collect();

            let [kind, amount, time] = parts.as_slice() else {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("Corrupted transaction at line {}", index + 2),
                ));
            };

            let deposit = match *kind {
                "D" => true,
                "W" => false,
                _ => return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid transaction type",
                )),
            };

            let amount: u64 = amount.parse().map_err(|_| {
                io::Error::new(io::ErrorKind::InvalidData, "Invalid transaction amount")
            })?;

            let time: u64 = time.parse().map_err(|_| {
                io::Error::new(io::ErrorKind::InvalidData, "Invalid transaction timestamp")
            })?;

            let previous_time = SystemTime::now();

            account.apply_loaded(deposit, amount, time, previous_time)?;
        }

        Ok(account)
    }

    fn apply_loaded(
        &mut self,
        deposit: bool,
        amount: u64,
        time: u64,
        _: SystemTime,
    ) -> io::Result<()> {
        let balance = if deposit {
            self.balance.checked_add(amount)
        } else {
            self.balance.checked_sub(amount)
        };

        let balance = balance.filter(|&b| amount > 0 && b <= MAX_BALANCE)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Invalid transaction history or balance",
                )
            })?;

        self.balance = balance;

        self.history.push(Transaction {
            deposit,
            amount,
            balance,
            time,
        });

        Ok(())
    }
}

fn ask(message: &str) -> io::Result<Option<String>> {
    print!("{message}");
    io::stdout().flush()?;

    let mut input = String::new();

    if io::stdin().read_line(&mut input)? == 0 {
        return Ok(None);
    }

    Ok(Some(input.trim().to_string()))
}

fn show_history(account: &Account) {
    if account.history.is_empty() {
        println!("No transactions yet.");
        return;
    }

    println!("\n{:<12} {:<12} {:>12} {:>14}", "TYPE", "TIMESTAMP", "AMOUNT", "BALANCE");
    println!("{}", "-".repeat(54));

    for t in account.history.iter().rev().take(20) {
        println!(
            "{:<12} {:<12} {:>12} {:>14}",
            if t.deposit { "Deposit" } else { "Withdrawal" },
            t.time,
            money(t.amount as u128),
            money(t.balance as u128)
        );
    }
}

fn show_stats(account: &Account) {
    println!("\n========== ACCOUNT STATISTICS ==========");
    println!("Current balance : {}", money(account.balance as u128));
    println!("Total deposited : {}", money(account.total(true)));
    println!("Total withdrawn : {}", money(account.total(false)));
    println!("Transactions    : {}", account.history.len());
    println!("========================================");
}

fn main() -> io::Result<()> {
    let mut account = match Account::load() {
        Ok(account) => account,
        Err(error) => {
            eprintln!("Database error: {error}");
            return Err(error);
        }
    };

    loop {
        println!("\n================================");
        println!("          RUSTBANK");
        println!("================================");
        println!("Balance: {}", money(account.balance as u128));
        println!("--------------------------------");
        println!("1. Deposit");
        println!("2. Withdraw");
        println!("3. Statistics");
        println!("4. Transaction History");
        println!("5. Exit");
        println!("--------------------------------");

        let Some(choice) = ask("Select option: ")? else {
            break;
        };

        match choice.as_str() {
            "1" | "2" => {
                let Some(input) = ask("Enter amount (₹): ")? else {
                    break;
                };

                let amount = match parse_amount(&input) {
                    Ok(amount) => amount,
                    Err(error) => {
                        println!("Error: {error}");
                        continue;
                    }
                };

                let mut updated = account.clone();

                match updated.apply(choice == "1", amount) {
                    Ok(()) => match updated.save() {
                        Ok(()) => {
                            account = updated;
                            println!("\nTransaction successful!");
                            println!("New balance: {}", money(account.balance as u128));
                        }
                        Err(error) => {
                            println!("Transaction not committed: {error}");
                        }
                    },
                    Err(error) => println!("Transaction failed: {error}"),
                }
            }

            "3" => show_stats(&account),

            "4" => show_history(&account),

            "5" => {
                println!("Thank you for banking with RustBank!");
                break;
            }

            _ => println!("Invalid choice. Select 1-5."),
        }
    }

    Ok(())
}
