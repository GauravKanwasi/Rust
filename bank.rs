use std::{fs, io::{self, Write}, time::{SystemTime, UNIX_EPOCH}};

const FILE: &str = "rustbank.dat";
const TEMP: &str = "rustbank.tmp";
const MAX: u64 = 100_000_000_000; // in paise

type Tx = (bool, u64, u64); // (is_deposit, amount, timestamp)

fn money(v: u64) -> String { format!("₹{}.{:02}", v / 100, v % 100) }

fn parse_amount(s: &str) -> Option<u64> {
    let s = s.trim();
    let (w, f) = s.split_once('.').unwrap_or((s, ""));
    if w.is_empty() || f.len() > 2 || !w.bytes().chain(f.bytes()).all(|b| b.is_ascii_digit()) {
        return None;
    }
    let paise: u64 = format!("{:0<2}", f).parse().ok()?;
    let amt = w.parse::<u64>().ok()?.checked_mul(100)?.checked_add(paise)?;
    (1..=MAX).contains(&amt).then_some(amt)
}

fn apply(bal: u64, dep: bool, amt: u64) -> Option<u64> {
    if dep { bal.checked_add(amt) } else { bal.checked_sub(amt) }.filter(|&b| b <= MAX)
}

fn balance(h: &[Tx]) -> u64 {
    h.iter().fold(0, |b, &(d, a, _)| apply(b, d, a).unwrap_or(b))
}

fn load() -> io::Result<Vec<Tx>> {
    let data = match fs::read_to_string(FILE) {
        Ok(d) => d,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(e),
    };
    let bad = || io::Error::new(io::ErrorKind::InvalidData, "Corrupted database");
    let (mut h, mut bal) = (vec![], 0);
    for line in data.lines() {
        let p: Vec<&str> = line.split('|').collect();
        let [k, a, t] = p[..] else { return Err(bad()) };
        if k != "D" && k != "W" { return Err(bad()); }
        let a: u64 = a.parse().map_err(|_| bad())?;
        let t: u64 = t.parse().map_err(|_| bad())?;
        bal = apply(bal, k == "D", a).ok_or_else(bad)?;
        h.push((k == "D", a, t));
    }
    Ok(h)
}

fn save(h: &[Tx]) -> io::Result<()> {
    let data: String = h.iter()
        .map(|&(d, a, t)| format!("{}|{a}|{t}\n", if d { "D" } else { "W" }))
        .collect();
    fs::write(TEMP, data)?;
    fs::rename(TEMP, FILE)
}

fn ask(msg: &str) -> Option<String> {
    print!("{msg}");
    io::stdout().flush().ok()?;
    let mut s = String::new();
    (io::stdin().read_line(&mut s).ok()? > 0).then(|| s.trim().to_string())
}

fn main() -> io::Result<()> {
    let mut hist = load().map_err(|e| { eprintln!("Database error: {e}"); e })?;

    loop {
        println!("\n=== RUSTBANK === Balance: {}", money(balance(&hist)));
        println!("1. Deposit  2. Withdraw  3. Statistics  4. History  5. Exit");
        let Some(choice) = ask("Select option: ") else { break };

        match choice.as_str() {
            "1" | "2" => {
                let Some(input) = ask("Enter amount (₹): ") else { break };
                let Some(amt) = parse_amount(&input) else {
                    println!("Invalid amount (e.g. 100 or 100.50, max ₹1,000,000,000)");
                    continue;
                };
                let dep = choice == "1";
                if apply(balance(&hist), dep, amt).is_none() {
                    println!("Failed: insufficient funds or balance limit exceeded");
                    continue;
                }
                let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
                hist.push((dep, amt, now));
                match save(&hist) {
                    Ok(()) => println!("Success! New balance: {}", money(balance(&hist))),
                    Err(e) => { hist.pop(); println!("Transaction not committed: {e}"); }
                }
            }
            "3" => {
                let total = |d| hist.iter().filter(|t| t.0 == d).map(|t| t.1 as u128).sum::<u128>();
                println!("Deposited: {}.{:02}", total(true) / 100, total(true) % 100);
                println!("Withdrawn: {}.{:02}", total(false) / 100, total(false) % 100);
                println!("Transactions: {}", hist.len());
            }
            "4" => {
                if hist.is_empty() { println!("No transactions yet."); }
                let mut bal = balance(&hist);
                for &(d, a, t) in hist.iter().rev().take(20) {
                    println!("{:<11} {t:<11} {:>12} {:>14}",
                        if d { "Deposit" } else { "Withdrawal" }, money(a), money(bal));
                    bal = if d { bal - a } else { bal + a };
                }
            }
            "5" => { println!("Thank you for banking with RustBank!"); break; }
            _ => println!("Invalid choice. Select 1-5."),
        }
    }
    Ok(())
}
