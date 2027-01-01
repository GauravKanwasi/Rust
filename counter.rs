use std::collections::HashMap;
use std::fmt;
use std::fs;
use std::io::{self, BufRead, IsTerminal, Read};
use std::process::ExitCode;

const WORDS_PER_MINUTE: f64 = 200.0;
const TOP_WORDS: usize = 5;
const RULE_WIDTH: usize = 40;

#[derive(Default)]
struct TextStats {
    words: usize,
    chars_no_space: usize,
    chars_with_space: usize,
    sentences: usize,
    lines: usize,
    avg_word_len: f64,
    longest_word: String,
    unique_words: usize,
    top_words: Vec<(String, usize)>,
}

impl TextStats {
    fn analyze(text: &str) -> Self {
        let mut stats = Self {
            chars_with_space: text.chars().filter(|&c| c != '\n' && c != '\r').count(),
            chars_no_space: text.chars().filter(|c| !c.is_whitespace()).count(),
            lines: text.lines().count(),
            ..Self::default()
        };

        let mut frequencies: HashMap<String, usize> = HashMap::new();
        let mut total_word_len = 0;
        let mut longest_len = 0;
        let mut open_sentence = false;

        for token in text.split_whitespace() {
            let word = token.trim_matches(|c: char| !c.is_alphanumeric());

            if !word.is_empty() {
                let len = word.chars().count();
                stats.words += 1;
                total_word_len += len;
                open_sentence = true;

                if len > longest_len {
                    longest_len = len;
                    stats.longest_word = word.to_string();
                }

                *frequencies.entry(word.to_lowercase()).or_insert(0) += 1;
            }

            if open_sentence && ends_sentence(token) {
                stats.sentences += 1;
                open_sentence = false;
            }
        }

        stats.sentences += usize::from(open_sentence);
        stats.unique_words = frequencies.len();

        if stats.words > 0 {
            stats.avg_word_len = total_word_len as f64 / stats.words as f64;
        }

        let mut ranked: Vec<_> = frequencies.into_iter().collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        ranked.truncate(TOP_WORDS);
        stats.top_words = ranked;

        stats
    }

    fn reading_time(&self) -> String {
        let secs = (self.words as f64 / WORDS_PER_MINUTE * 60.0).ceil();
        if secs < 60.0 {
            format!("{secs:.0} sec")
        } else {
            format!("{:.1} min", secs / 60.0)
        }
    }
}

impl fmt::Display for TextStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let rule = "─".repeat(RULE_WIDTH);
        let rows = [
            ("Words", self.words.to_string()),
            ("Unique words", self.unique_words.to_string()),
            ("Characters (no spaces)", self.chars_no_space.to_string()),
            ("Characters (with spaces)", self.chars_with_space.to_string()),
            ("Sentences", self.sentences.to_string()),
            ("Lines", self.lines.to_string()),
            ("Avg word length", format!("{:.2}", self.avg_word_len)),
            ("Longest word", self.longest_word.clone()),
            ("Est. reading time", self.reading_time()),
        ];

        writeln!(f, "{rule}\n TEXT ANALYSIS REPORT\n{rule}")?;
        for (label, value) in rows {
            writeln!(f, " {label:<24} {value:>13}")?;
        }

        if !self.top_words.is_empty() {
            writeln!(f, "{rule}\n TOP WORDS\n{rule}")?;
            for (word, count) in &self.top_words {
                writeln!(f, " {word:<24} {count:>13}")?;
            }
        }

        write!(f, "{rule}")
    }
}

fn ends_sentence(token: &str) -> bool {
    token
        .trim_end_matches(['"', '\'', ')', ']', '}', '”', '’', '»'])
        .ends_with(['.', '!', '?', '…', '。', '！', '？', '।'])
}

fn read_input() -> io::Result<String> {
    if let Some(path) = std::env::args_os().nth(1) {
        return fs::read_to_string(path);
    }

    let mut stdin = io::stdin().lock();

    if !stdin.is_terminal() {
        let mut text = String::new();
        stdin.read_to_string(&mut text)?;
        return Ok(text);
    }

    eprintln!("Enter text (press Enter on an empty line to finish):");
    let mut lines = Vec::new();
    for line in stdin.lines() {
        let line = line?;
        if line.is_empty() {
            break;
        }
        lines.push(line);
    }
    Ok(lines.join("\n"))
}

fn main() -> ExitCode {
    let input = match read_input() {
        Ok(input) => input,
        Err(error) => {
            eprintln!("Failed to read input: {error}");
            return ExitCode::FAILURE;
        }
    };

    let text = input.trim();
    if text.is_empty() {
        eprintln!("No input provided.");
        return ExitCode::FAILURE;
    }

    println!("{}", TextStats::analyze(text));
    ExitCode::SUCCESS
}
