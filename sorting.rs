use std::cmp::Reverse;
use std::fmt;
use std::io;

#[derive(Debug)]
struct User {
    name: String,
    age: u32,
}

impl User {
    fn new(name: impl Into<String>, age: u32) -> Self {
        Self { name: name.into(), age }
    }
}

impl fmt::Display for User {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.name, self.age)
    }
}

fn main() -> io::Result<()> {
    let mut numbers = [42, 7, 19, 73, 3, 25];
    println!("Original: {numbers:?}");

    numbers.sort_unstable();
    println!("Ascending: {numbers:?}");

    numbers.sort_unstable_by_key(|&n| Reverse(n));
    println!("Descending: {numbers:?}");

    let mut users = [
        User::new("Gaurav", 30),
        User::new("Amit", 25),
        User::new("Neha", 28),
    ];
    users.sort_by_key(|user| user.age);

    println!("\nUsers sorted by age:");
    for user in &users {
        println!("  {user}");
    }

    println!("\nEnter words separated by spaces:");
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;

    let mut words: Vec<&str> = input.split_whitespace().collect();

    if words.is_empty() {
        println!("No words entered.");
    } else {
        words.sort_unstable_by_key(|word| word.to_lowercase());
        println!("Sorted input: {}", words.join(" "));
    }

    Ok(())
}
