use std::{
    fmt,
    fs::{self, OpenOptions},
    io::{self, Write},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

const DB_FILE: &str = "rustbank.dat";
const MAX_BALANCE: u64 = 100_000_000_000; // ₹100 crore, in paise
const HISTORY_SHOWN: usize = 20;

// ───────────────────────────── Types ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Deposit,
    Withdrawal,
}

impl Kind {
    fn code(self) -> char {
        match self {
            Kind::Deposit => 'D',
            Kind::Withdrawal => 'W',
        }
    }

    fn from_code(s: &str) -> Option<Self> {
        match s {
            "D" => Some(Kind::Deposit),
            "W" => Some(Kind::Withdrawal),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Kind::Deposit => "Deposit",
            Kind::Withdrawal => "Withdrawal",
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Tx {
    kind: Kind,
    amount: u64,    // paise
    timestamp: u64, // unix seconds
}

#[derive(Debug, PartialEq)]
enum TxError {
    InsufficientFunds,
    LimitExceeded,
}

impl fmt::Display for TxError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            TxError::InsufficientFunds => write!(f, "insufficient funds"),
            TxError::LimitExceeded => write!(f, "balance limit of {} would be exceeded", Money(MAX_BALANCE.into())),
        }
    }
}

/// Paise wrapper that displays as ₹1,23,456.78 (Indian digit grouping).
struct Money(u128);

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "₹{}.{:02}", group_indian(self.0 / 100), self.0 % 100)
    }
}

fn money(paise: u64) -> Money {
    Money(paise.into())
}

fn group_indian(n: u128) -> String {
    let s = n.to_string();
    if s.len() <= 3 {
        return s;
    }
    let (head, tail) = s.split_at(s.len() - 3);
    let mut out = String::new();
    for (i, c) in head.chars().enumerate() {
        if i > 0 && (head.len() - i) % 2 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    format!("{out},{tail}")
}

// ───────────────────────────── Parsing ─────────────────────────────

/// Accepts "100", "100.5", "100.50", "₹1,000.00". Returns paise in 1..=MAX_BALANCE.
fn parse_amount(input: &str) -> Option<u64> {
    let cleaned = input.trim().trim_start_matches('₹').replace(',', "");
    let (whole, frac) = cleaned.split_once('.').unwrap_or((&cleaned, ""));
    if whole.is_empty() || frac.len() > 2 || !whole.bytes().chain(frac.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    let paise: u64 = format!("{frac:0<2}").parse().ok()?;
    let amount = whole.parse::<u64>().ok()?.checked_mul(100)?.checked_add(paise)?;
    (1..=MAX_BALANCE).contains(&amount).then_some(amount)
}

/// Formats unix seconds as "YYYY-MM-DD HH:MM UTC" (Howard Hinnant's civil-from-days).
fn format_time(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02} {:02}:{:02} UTC", rem / 3600, rem % 3600 / 60)
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

// ───────────────────────────── Bank ─────────────────────────────

#[derive(Default)]
struct Bank {
    history: Vec<Tx>,
    balance: u64,
}

impl Bank {
    /// Computes the balance a transaction would produce, without applying it.
    fn preview(&self, kind: Kind, amount: u64) -> Result<u64, TxError> {
        match kind {
            Kind::Deposit => self
                .balance
                .checked_add(amount)
                .filter(|&b| b <= MAX_BALANCE)
                .ok_or(TxError::LimitExceeded),
            Kind::Withdrawal => self.balance.checked_sub(amount).ok_or(TxError::InsufficientFunds),
        }
    }

    fn load(path: &Path) -> io::Result<Self> {
        let data = match fs::read_to_string(path) {
            Ok(d) => d,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e),
        };

        let mut bank = Self::default();
        for (n, line) in data.lines().enumerate() {
            let bad = |why: &str| io::Error::new(io::ErrorKind::InvalidData, format!("line {}: {why}", n + 1));

            let mut parts = line.split('|');
            let (Some(k), Some(a), Some(t), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
                return Err(bad("expected 3 fields"));
            };
            let kind = Kind::from_code(k).ok_or_else(|| bad("unknown transaction type"))?;
            let amount: u64 = a.parse().map_err(|_| bad("invalid amount"))?;
            let timestamp: u64 = t.parse().map_err(|_| bad("invalid timestamp"))?;
            if !(1..=MAX_BALANCE).contains(&amount) {
                return Err(bad("amount out of range"));
            }
            bank.balance = bank.preview(kind, amount).map_err(|e| bad(&e.to_string()))?;
            bank.history.push(Tx { kind, amount, timestamp });
        }
        Ok(bank)
    }

    /// Durably appends the transaction to disk, then updates in-memory state.
    /// If the write fails, memory is left untouched.
    fn commit(&mut self, path: &Path, kind: Kind, amount: u64) -> Result<(), String> {
        let new_balance = self.preview(kind, amount).map_err(|e| e.to_string())?;
        let tx = Tx { kind, amount, timestamp: now() };

        let write = || -> io::Result<()> {
            let mut f = OpenOptions::new().create(true).append(true).open(path)?;
            // One write call per line keeps records from interleaving or tearing.
            f.write_all(format!("{}|{}|{}\n", tx.kind.code(), tx.amount, tx.timestamp).as_bytes())?;
            f.sync_data()
        };
        write().map_err(|e| format!("could not save transaction: {e}"))?;

        self.balance = new_balance;
        self.history.push(tx);
        Ok(())
    }

    fn total(&self, kind: Kind) -> (u128, usize) {
        self.history
            .iter()
            .filter(|t| t.kind == kind)
            .fold((0, 0), |(sum, n), t| (sum + u128::from(t.amount), n + 1))
    }
}

// ───────────────────────────── UI ─────────────────────────────

fn ask(msg: &str) -> Option<String> {
    print!("{msg}");
    io::stdout().flush().ok()?;
    let mut s = String::new();
    (io::stdin().read_line(&mut s).ok()? > 0).then(|| s.trim().to_string())
}

fn show_stats(bank: &Bank) {
    let (dep, dep_n) = bank.total(Kind::Deposit);
    let (wd, wd_n) = bank.total(Kind::Withdrawal);
    println!("Deposited: {} ({dep_n} transactions)", Money(dep));
    println!("Withdrawn: {} ({wd_n} transactions)", Money(wd));
    println!("Total transactions: {}", bank.history.len());
}

fn show_history(bank: &Bank) {
    if bank.history.is_empty() {
        println!("No transactions yet.");
        return;
    }
    println!("{:<10}  {:<20}  {:>16}  {:>18}", "Type", "When", "Amount", "Balance after");
    let mut bal = bank.balance;
    for tx in bank.history.iter().rev().take(HISTORY_SHOWN) {
        println!(
            "{:<10}  {:<20}  {:>16}  {:>18}",
            tx.kind.label(),
            format_time(tx.timestamp),
            money(tx.amount).to_string(),
            money(bal).to_string()
        );
        // Walk backwards: undo this transaction to get the previous balance.
        bal = match tx.kind {
            Kind::Deposit => bal - tx.amount,
            Kind::Withdrawal => bal + tx.amount,
        };
    }
    if bank.history.len() > HISTORY_SHOWN {
        println!("... showing latest {HISTORY_SHOWN} of {}", bank.history.len());
    }
}

fn main() {
    let path = Path::new(DB_FILE);
    let mut bank = match Bank::load(path) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("Database error in {DB_FILE}: {e}");
            std::process::exit(1);
        }
    };

    loop {
        println!("\n=== RUSTBANK === Balance: {}", money(bank.balance));
        println!("1. Deposit  2. Withdraw  3. Statistics  4. History  5. Exit");
        let Some(choice) = ask("Select option: ") else { break };

        match choice.as_str() {
            "1" | "2" => {
                let kind = if choice == "1" { Kind::Deposit } else { Kind::Withdrawal };
                let Some(input) = ask("Enter amount (₹): ") else { break };
                let Some(amount) = parse_amount(&input) else {
                    println!("Invalid amount. Examples: 100, 100.50, 1,00,000 (max {}).", money(MAX_BALANCE));
                    continue;
                };
                match bank.commit(path, kind, amount) {
                    Ok(()) => println!("{} of {} successful. New balance: {}", kind.label(), money(amount), money(bank.balance)),
                    Err(e) => println!("Failed: {e}"),
                }
            }
            "3" => show_stats(&bank),
            "4" => show_history(&bank),
            "5" => {
                println!("Thank you for banking with RustBank!");
                break;
            }
            _ => println!("Invalid choice. Select 1-5."),
        }
    }
}

// ───────────────────────────── Tests ─────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_amounts() {
        assert_eq!(parse_amount("100"), Some(10_000));
        assert_eq!(parse_amount("100.5"), Some(10_050));
        assert_eq!(parse_amount("₹1,000.25"), Some(100_025));
        assert_eq!(parse_amount("0.01"), Some(1));
        for bad in ["", "0", "0.00", "-5", "1.234", ".5", "abc", "1e3", "1000000000.01", "99999999999999999999"] {
            assert_eq!(parse_amount(bad), None, "{bad:?}");
        }
        assert_eq!(parse_amount("1000000000"), Some(MAX_BALANCE));
    }

    #[test]
    fn formats_money_indian_style() {
        assert_eq!(money(5).to_string(), "₹0.05");
        assert_eq!(money(99_999).to_string(), "₹999.99");
        assert_eq!(money(123_456_78).to_string(), "₹1,23,456.78");
        assert_eq!(money(MAX_BALANCE).to_string(), "₹1,00,00,00,000.00");
    }

    #[test]
    fn formats_time() {
        assert_eq!(format_time(0), "1970-01-01 00:00 UTC");
        assert_eq!(format_time(1_700_000_000), "2023-11-14 22:13 UTC");
        assert_eq!(format_time(951_782_400), "2000-02-29 00:00 UTC"); // leap day
    }

    #[test]
    fn enforces_limits() {
        let bank = Bank { balance: 500, history: vec![] };
        assert_eq!(bank.preview(Kind::Withdrawal, 501), Err(TxError::InsufficientFunds));
        assert_eq!(bank.preview(Kind::Withdrawal, 500), Ok(0));
        assert_eq!(bank.preview(Kind::Deposit, MAX_BALANCE), Err(TxError::LimitExceeded));
        assert_eq!(bank.preview(Kind::Deposit, MAX_BALANCE - 500), Ok(MAX_BALANCE));
    }

    #[test]
    fn persists_and_reloads() {
        let path = std::env::temp_dir().join(format!("rustbank_test_{}.dat", std::process::id()));
        let _ = fs::remove_file(&path);

        let mut bank = Bank::load(&path).unwrap();
        bank.commit(&path, Kind::Deposit, 10_000).unwrap();
        bank.commit(&path, Kind::Withdrawal, 2_500).unwrap();
        assert!(bank.commit(&path, Kind::Withdrawal, 99_999).is_err());

        let reloaded = Bank::load(&path).unwrap();
        assert_eq!(reloaded.balance, 7_500);
        assert_eq!(reloaded.history.len(), 2);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn rejects_corrupt_files() {
        let path = std::env::temp_dir().join(format!("rustbank_corrupt_{}.dat", std::process::id()));
        for content in ["X|100|0\n", "D|abc|0\n", "D|100\n", "W|100|0\n", "D|100|0|extra\n"] {
            fs::write(&path, content).unwrap();
            assert!(Bank::load(&path).is_err(), "{content:?}");
        }
        let _ = fs::remove_file(&path);
    }
}
