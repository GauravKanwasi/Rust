use std::io::{self, BufRead, Write};
use std::str::FromStr;

const CAP: usize = 5;
const MENU: &str = "\n1 Push\n2 Pop\n3 Peek\n4 Is Empty\n5 Is Full\n6 Size\n7 Display\n8 Exit";

/// Re-prompts until the input parses. Returns `None` on EOF.
fn ask<T: FromStr>(i: &mut impl BufRead, o: &mut impl Write, msg: &str) -> io::Result<Option<T>> {
    loop {
        write!(o, "{msg}")?;
        o.flush()?;
        let mut line = String::new();
        if i.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        match line.trim().parse() {
            Ok(v) => return Ok(Some(v)),
            Err(_) => writeln!(o, "Invalid input, please try again.")?,
        }
    }
}

fn run(i: &mut impl BufRead, o: &mut impl Write, cap: usize) -> io::Result<()> {
    let mut st: Vec<i32> = Vec::with_capacity(cap);
    loop {
        writeln!(o, "{MENU}")?;
        let Some(choice) = ask::<u32>(i, o, "Enter Choice: ")? else { return Ok(()) };
        match choice {
            1 => {
                let Some(v) = ask::<i32>(i, o, "Enter Value: ")? else { return Ok(()) };
                if st.len() == cap {
                    writeln!(o, "Stack Overflow")?
                } else {
                    st.push(v);
                    writeln!(o, "Pushed {v}")?
                }
            }
            2 => match st.pop() {
                Some(v) => writeln!(o, "Popped {v}")?,
                None => writeln!(o, "Stack Underflow")?,
            },
            3 => match st.last() {
                Some(v) => writeln!(o, "Top Element {v}")?,
                None => writeln!(o, "Stack is Empty")?,
            },
            4 => writeln!(o, "{}", st.is_empty())?,
            5 => writeln!(o, "{}", st.len() >= cap)?,
            6 => writeln!(o, "Stack Size {}", st.len())?,
            7 if st.is_empty() => writeln!(o, "Stack is Empty")?,
            7 => st.iter().rev().try_for_each(|v| writeln!(o, "{v}"))?,
            8 => return Ok(()),
            _ => writeln!(o, "Invalid Choice")?,
        }
    }
}

fn main() -> io::Result<()> {
    run(&mut io::stdin().lock(), &mut io::stdout().lock(), CAP)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(script: &str, cap: usize) -> String {
        let mut out = Vec::new();
        run(&mut script.as_bytes(), &mut out, cap).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn push_pop() {
        let out = session("1\n5\n2\n8\n", 3);
        assert!(out.contains("Pushed 5") && out.contains("Popped 5"));
    }

    #[test]
    fn overflow_underflow() {
        assert!(session("1\n1\n1\n2\n8\n", 1).contains("Stack Overflow"));
        assert!(session("2\n8\n", 1).contains("Stack Underflow"));
    }

    #[test]
    fn zero_capacity_is_full() {
        let out = session("5\n1\n1\n8\n", 0);
        assert!(out.contains("true") && out.contains("Stack Overflow"));
    }

    #[test]
    fn display_top_down() {
        assert!(session("1\n1\n1\n2\n7\n8\n", 3).contains("2\n1\n"));
    }

    #[test]
    fn bad_input_and_eof() {
        let out = session("abc\n9\n8\n", 3);
        assert!(out.contains("Invalid input") && out.contains("Invalid Choice"));
        assert!(session("1\n", 3).contains("Enter Value"));
    }
}
