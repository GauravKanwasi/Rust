fn main() {
    let mut numbers = [45, 12, 89, 3, 67, 23];
    numbers.sort_unstable_by(|a, b| b.cmp(a));

    let mut names = ["Alice", "Charlie", "Bob", "David"];
    names.sort_unstable_by(|a, b| b.cmp(a));

    println!(
        "Reverse sorted numbers:\n{}",
        numbers.map(|n| n.to_string()).join(" ")
    );
    println!("\nReverse sorted names:\n{}", names.join("\n"));
}
