use std::io::{self, Write};

fn is_sparse(s: &str) -> bool {
    s.chars().zip(s.chars().skip(1)).all(|(a, b)| a != b)
}

fn main() -> io::Result<()> {
    print!("Enter a string: ");
    io::stdout().flush()?;

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let input = input.trim_end_matches(['\r', '\n']);

    let verdict = if is_sparse(input) { "SPARSE" } else { "NOT sparse" };
    println!("The string \"{}\" is {}.", input, verdict);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::is_sparse;

    #[test]
    fn empty_and_single() {
        assert!(is_sparse(""));
        assert!(is_sparse("a"));
    }

    #[test]
    fn sparse_strings() {
        assert!(is_sparse("abab"));
        assert!(is_sparse("aba a"));
    }

    #[test]
    fn non_sparse_strings() {
        assert!(!is_sparse("aab"));
        assert!(!is_sparse("abcc"));
        assert!(!is_sparse("héé"));
    }
}
