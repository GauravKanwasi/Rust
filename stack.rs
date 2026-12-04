use std::fmt;
use std::io::{self, BufRead, Write};
use std::str::FromStr;

const CAPACITY: usize = 5;

const MENU: &str = "\n1 Push\n2 Pop\n3 Peek\n4 Is Empty\n5 Is Full\n6 Size\n7 Display\n8 Exit";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StackError {
    Overflow,
    Underflow,
}

impl fmt::Display for StackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow => write!(f, "Stack Overflow"),
            Self::Underflow => write!(f, "Stack Underflow"),
        }
    }
}

impl std::error::Error for StackError {}

#[derive(Debug, Clone)]
struct Stack<T> {
    data: Vec<T>,
    capacity: usize,
}

impl<T> Stack<T> {
    fn new(capacity: usize) -> Self {
        Self {
            data: Vec::with_capacity(capacity),
            capacity,
        }
    }

    fn push(&mut self, value: T) -> Result<(), StackError> {
        if self.is_full() {
            return Err(StackError::Overflow);
        }
        self.data.push(value);
        Ok(())
    }

    fn pop(&mut self) -> Result<T, StackError> {
        self.data.pop().ok_or(StackError::Underflow)
    }

    fn peek(&self) -> Option<&T> {
        self.data.last()
    }

    fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    fn is_full(&self) -> bool {
        self.data.len() >= self.capacity
    }

    fn len(&self) -> usize {
        self.data.len()
    }

    fn iter_top_down(&self) -> impl Iterator<Item = &T> {
        self.data.iter().rev()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Command {
    Push,
    Pop,
    Peek,
    IsEmpty,
    IsFull,
    Size,
    Display,
    Exit,
}

impl TryFrom<u32> for Command {
    type Error = ();

    fn try_from(n: u32) -> Result<Self, ()> {
        Ok(match n {
            1 => Self::Push,
            2 => Self::Pop,
            3 => Self::Peek,
            4 => Self::IsEmpty,
            5 => Self::IsFull,
            6 => Self::Size,
            7 => Self::Display,
            8 => Self::Exit,
            _ => return Err(()),
        })
    }
}

/// Returns `Ok(None)` on EOF so the caller can exit cleanly.
fn prompt<T: FromStr>(
    input: &mut impl BufRead,
    output: &mut impl Write,
    message: &str,
) -> io::Result<Option<T>> {
    loop {
        write!(output, "{message}")?;
        output.flush()?;

        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        match line.trim().parse() {
            Ok(value) => return Ok(Some(value)),
            Err(_) => writeln!(output, "Invalid input, please try again.")?,
        }
    }
}

fn run(
    input: &mut impl BufRead,
    output: &mut impl Write,
    stack: &mut Stack<i32>,
) -> io::Result<()> {
    loop {
        writeln!(output, "{MENU}")?;

        let Some(choice) = prompt::<u32>(input, output, "Enter Choice: ")? else {
            return Ok(());
        };
        let Ok(command) = Command::try_from(choice) else {
            writeln!(output, "Invalid Choice")?;
            continue;
        };

        match command {
            Command::Push => {
                let Some(value) = prompt::<i32>(input, output, "Enter Value: ")? else {
                    return Ok(());
                };
                match stack.push(value) {
                    Ok(()) => writeln!(output, "Pushed {value}")?,
                    Err(e) => writeln!(output, "{e}")?,
                }
            }
            Command::Pop => match stack.pop() {
                Ok(value) => writeln!(output, "Popped {value}")?,
                Err(e) => writeln!(output, "{e}")?,
            },
            Command::Peek => match stack.peek() {
                Some(value) => writeln!(output, "Top Element {value}")?,
                None => writeln!(output, "Stack is Empty")?,
            },
            Command::IsEmpty => writeln!(output, "{}", stack.is_empty())?,
            Command::IsFull => writeln!(output, "{}", stack.is_full())?,
            Command::Size => writeln!(output, "Stack Size {}", stack.len())?,
            Command::Display => {
                if stack.is_empty() {
                    writeln!(output, "Stack is Empty")?;
                } else {
                    for value in stack.iter_top_down() {
                        writeln!(output, "{value}")?;
                    }
                }
            }
            Command::Exit => return Ok(()),
        }
    }
}

fn main() -> io::Result<()> {
    let mut stack = Stack::new(CAPACITY);
    run(&mut io::stdin().lock(), &mut io::stdout().lock(), &mut stack)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn session(script: &str, capacity: usize) -> String {
        let mut stack = Stack::new(capacity);
        let mut out = Vec::new();
        run(&mut Cursor::new(script), &mut out, &mut stack).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn push_pop_lifo() {
        let mut s = Stack::new(3);
        s.push(1).unwrap();
        s.push(2).unwrap();
        assert_eq!(s.pop(), Ok(2));
        assert_eq!(s.pop(), Ok(1));
    }

    #[test]
    fn overflow_and_underflow() {
        let mut s = Stack::new(1);
        assert_eq!(s.pop(), Err(StackError::Underflow));
        s.push(10).unwrap();
        assert_eq!(s.push(20), Err(StackError::Overflow));
        assert!(s.is_full());
    }

    #[test]
    fn peek_does_not_remove() {
        let mut s = Stack::new(2);
        assert_eq!(s.peek(), None);
        s.push(7).unwrap();
        assert_eq!(s.peek(), Some(&7));
        assert_eq!(s.len(), 1);
    }

    #[test]
    fn zero_capacity_is_always_full() {
        let mut s = Stack::new(0);
        assert!(s.is_full());
        assert_eq!(s.push(1), Err(StackError::Overflow));
    }

    #[test]
    fn display_goes_top_down() {
        let mut s = Stack::new(3);
        s.push(1).unwrap();
        s.push(2).unwrap();
        assert_eq!(s.iter_top_down().copied().collect::<Vec<_>>(), [2, 1]);
    }

    #[test]
    fn command_parsing() {
        assert_eq!(Command::try_from(1), Ok(Command::Push));
        assert_eq!(Command::try_from(8), Ok(Command::Exit));
        assert_eq!(Command::try_from(0), Err(()));
        assert_eq!(Command::try_from(9), Err(()));
    }

    #[test]
    fn session_push_then_pop() {
        let out = session("1\n5\n2\n8\n", 3);
        assert!(out.contains("Pushed 5"));
        assert!(out.contains("Popped 5"));
    }

    #[test]
    fn session_reports_overflow() {
        let out = session("1\n1\n1\n2\n8\n", 1);
        assert!(out.contains("Stack Overflow"));
    }

    #[test]
    fn session_retries_bad_input() {
        let out = session("abc\n9\n8\n", 3);
        assert!(out.contains("Invalid input, please try again."));
        assert!(out.contains("Invalid Choice"));
    }

    #[test]
    fn session_exits_cleanly_on_eof() {
        assert!(session("", 3).contains("Enter Choice"));
        assert!(session("1\n", 3).contains("Enter Value"));
    }
}
