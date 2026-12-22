use std::cmp::Reverse;

fn main() {
    let mut numbers = [45, 12, 89, 3, 67, 23];
    numbers.sort_unstable_by_key(|&n| Reverse(n));

    println!("Reverse sorted numbers:");
    println!("{}", numbers.map(|n| n.to_string()).join(" "));

    let mut names = ["Alice", "Charlie", "Bob", "David"];
    names.sort_unstable_by_key(|&name| Reverse(name));

    println!("\nReverse sorted names:");
    println!("{}", names.join("\n"));
}
