use std::fmt;
use std::io::{self, Write};
use std::str::FromStr;

const CAPACITY: usize = 5;

#[derive(Debug, PartialEq, Eq)]
enum StackError {
    Overflow,
    Underflow,
}

impl fmt::Display for StackError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StackError::Overflow => write!(f, "Stack Overflow"),
            StackError::Underflow => write!(f, "Stack Underflow"),
        }
    }
}

impl std::error::Error for StackError {}

/// A fixed-capacity stack. Pure data structure: no printing, no I/O.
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

    /// Iterates from the top of the stack to the bottom.
    fn iter_top_down(&self) -> impl Iterator<Item = &T> {
        self.data.iter().rev()
    }
}

/// Prompts until the user enters a valid `T`.
/// Returns `Ok(None)` on EOF (e.g. Ctrl-D) so the program can exit cleanly.
fn prompt<T: FromStr>(message: &str) -> io::Result<Option<T>> {
    let stdin = io::stdin();
    loop {
        print!("{message}");
        io::stdout().flush()?;

        let mut line = String::new();
        if stdin.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        match line.trim().parse() {
            Ok(value) => return Ok(Some(value)),
            Err(_) => println!("Invalid input, please try again."),
        }
    }
}

const MENU: &str = "\n1 Push\n2 Pop\n3 Peek\n4 Is Empty\n5 Is Full\n6 Size\n7 Display\n8 Exit";

fn main() -> io::Result<()> {
    let mut stack: Stack<i32> = Stack::new(CAPACITY);

    loop {
        println!("{MENU}");
        let Some(choice) = prompt::<u32>("Enter Choice: ")? else {
            break;
        };

        match choice {
            1 => {
                let Some(value) = prompt::<i32>("Enter Value: ")? else {
                    break;
                };
                match stack.push(value) {
                    Ok(()) => println!("Pushed {value}"),
                    Err(e) => println!("{e}"),
                }
            }
            2 => match stack.pop() {
                Ok(value) => println!("Popped {value}"),
                Err(e) => println!("{e}"),
            },
            3 => match stack.peek() {
                Some(value) => println!("Top Element {value}"),
                None => println!("Stack is Empty"),
            },
            4 => println!("{}", stack.is_empty()),
            5 => println!("{}", stack.is_full()),
            6 => println!("Stack Size {}", stack.len()),
            7 => {
                if stack.is_empty() {
                    println!("Stack is Empty");
                } else {
                    for value in stack.iter_top_down() {
                        println!("{value}");
                    }
                }
            }
            8 => break,
            _ => println!("Invalid Choice"),
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
