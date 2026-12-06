use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static SEED_COUNTER: AtomicU64 = AtomicU64::new(0);

fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[derive(Debug, Clone)]
struct Pcg32 {
    state: u64,
    inc: u64,
}

impl Pcg32 {
    const MULTIPLIER: u64 = 6_364_136_223_846_793_005;

    fn from_entropy() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        let counter = SEED_COUNTER.fetch_add(1, Ordering::Relaxed);
        Self::with_seed(splitmix64(nanos ^ splitmix64(counter)))
    }

    fn with_seed(seed: u64) -> Self {
        let mut rng = Self {
            state: 0,
            inc: splitmix64(seed ^ 0xDA3E_39CB_94B9_5B9B) | 1,
        };
        rng.next_u32();
        rng.state = rng.state.wrapping_add(seed);
        rng.next_u32();
        rng
    }

    fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(Self::MULTIPLIER).wrapping_add(self.inc);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xorshifted.rotate_right(rot)
    }

    fn below(&mut self, bound: u32) -> u32 {
        assert!(bound > 0, "bound must be greater than zero");
        let mut m = u64::from(self.next_u32()) * u64::from(bound);
        let mut low = m as u32;
        if low < bound {
            let threshold = bound.wrapping_neg() % bound;
            while low < threshold {
                m = u64::from(self.next_u32()) * u64::from(bound);
                low = m as u32;
            }
        }
        (m >> 32) as u32
    }

    fn range_inclusive(&mut self, min: usize, max: usize) -> usize {
        assert!(min <= max, "min must not exceed max");
        let span = (max - min)
            .checked_add(1)
            .and_then(|s| u32::try_from(s).ok())
            .expect("range too large");
        min + self.below(span) as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GeneratorError {
    EmptyCharset,
    NonAsciiCharset,
}

impl fmt::Display for GeneratorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyCharset => write!(f, "character set must not be empty"),
            Self::NonAsciiCharset => write!(f, "character set must contain only ASCII bytes"),
        }
    }
}

impl std::error::Error for GeneratorError {}

#[derive(Debug, Clone, Copy)]
enum CharSet {
    Lowercase,
    Uppercase,
    Digits,
    Alphanumeric,
    Symbols,
    All,
    Custom(&'static [u8]),
}

impl CharSet {
    const LOWER: &'static [u8] = b"abcdefghijklmnopqrstuvwxyz";
    const UPPER: &'static [u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    const DIGITS: &'static [u8] = b"0123456789";
    const SYMBOLS: &'static [u8] = b"!@#$%^&*()-_=+[]{}|;:,.<>?";
    const ALPHANUMERIC: &'static [u8] =
        b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    const ALL: &'static [u8] =
        b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*()-_=+[]{}|;:,.<>?";

    fn bytes(self) -> &'static [u8] {
        match self {
            Self::Lowercase => Self::LOWER,
            Self::Uppercase => Self::UPPER,
            Self::Digits => Self::DIGITS,
            Self::Alphanumeric => Self::ALPHANUMERIC,
            Self::Symbols => Self::SYMBOLS,
            Self::All => Self::ALL,
            Self::Custom(b) => b,
        }
    }

    fn validated(self) -> Result<&'static [u8], GeneratorError> {
        let bytes = self.bytes();
        if bytes.is_empty() {
            Err(GeneratorError::EmptyCharset)
        } else if !bytes.is_ascii() {
            Err(GeneratorError::NonAsciiCharset)
        } else {
            Ok(bytes)
        }
    }
}

struct WordGenerator {
    rng: Pcg32,
    alphabet: &'static [u8],
}

impl WordGenerator {
    fn new(charset: CharSet) -> Result<Self, GeneratorError> {
        Ok(Self {
            rng: Pcg32::from_entropy(),
            alphabet: charset.validated()?,
        })
    }

    fn with_seed(seed: u64, charset: CharSet) -> Result<Self, GeneratorError> {
        Ok(Self {
            rng: Pcg32::with_seed(seed),
            alphabet: charset.validated()?,
        })
    }

    fn generate_into(&mut self, length: usize, out: &mut String) {
        out.reserve(length);
        let len = self.alphabet.len() as u32;
        for _ in 0..length {
            let idx = self.rng.below(len) as usize;
            out.push(self.alphabet[idx] as char);
        }
    }

    fn generate(&mut self, length: usize) -> String {
        let mut word = String::with_capacity(length);
        self.generate_into(length, &mut word);
        word
    }

    fn generate_variable(&mut self, min_len: usize, max_len: usize) -> String {
        let length = self.rng.range_inclusive(min_len, max_len);
        self.generate(length)
    }

    fn generate_batch(&mut self, count: usize, length: usize) -> Vec<String> {
        (0..count).map(|_| self.generate(length)).collect()
    }

    fn generate_batch_variable(
        &mut self,
        count: usize,
        min_len: usize,
        max_len: usize,
    ) -> Vec<String> {
        (0..count)
            .map(|_| self.generate_variable(min_len, max_len))
            .collect()
    }
}

fn print_section(title: &str, words: &[String]) {
    println!("=== {title} ===");
    for word in words {
        println!("{word}");
    }
    println!();
}

fn main() -> Result<(), GeneratorError> {
    let mut gen = WordGenerator::new(CharSet::Lowercase)?;
    print_section("Fixed Length (Lowercase)", &gen.generate_batch(6, 6));

    let mut gen = WordGenerator::new(CharSet::Alphanumeric)?;
    print_section(
        "Variable Length (Alphanumeric)",
        &gen.generate_batch_variable(6, 4, 10),
    );

    let mut gen = WordGenerator::with_seed(42, CharSet::All)?;
    print_section("Fixed Seed / Reproducible (All chars)", &gen.generate_batch(6, 8));

    let mut gen = WordGenerator::new(CharSet::Custom(b"AEIOU01"))?;
    print_section("Custom Charset", &gen.generate_batch(6, 6));

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_is_reproducible() {
        let mut a = WordGenerator::with_seed(7, CharSet::All).unwrap();
        let mut b = WordGenerator::with_seed(7, CharSet::All).unwrap();
        assert_eq!(a.generate_batch(10, 12), b.generate_batch(10, 12));
    }

    #[test]
    fn different_seeds_differ() {
        let mut a = WordGenerator::with_seed(1, CharSet::All).unwrap();
        let mut b = WordGenerator::with_seed(2, CharSet::All).unwrap();
        assert_ne!(a.generate(32), b.generate(32));
    }

    #[test]
    fn fixed_length_and_charset_respected() {
        let mut gen = WordGenerator::new(CharSet::Digits).unwrap();
        let word = gen.generate(50);
        assert_eq!(word.len(), 50);
        assert!(word.bytes().all(|b| b.is_ascii_digit()));
    }

    #[test]
    fn variable_length_is_inclusive() {
        let mut gen = WordGenerator::with_seed(3, CharSet::Lowercase).unwrap();
        let mut seen_min = false;
        let mut seen_max = false;
        for _ in 0..1000 {
            let len = gen.generate_variable(2, 4).len();
            assert!((2..=4).contains(&len));
            seen_min |= len == 2;
            seen_max |= len == 4;
        }
        assert!(seen_min && seen_max);
    }

    #[test]
    fn zero_length_is_empty() {
        let mut gen = WordGenerator::new(CharSet::Lowercase).unwrap();
        assert!(gen.generate(0).is_empty());
    }

    #[test]
    fn invalid_custom_charsets_rejected() {
        assert_eq!(
            WordGenerator::new(CharSet::Custom(b"")).err(),
            Some(GeneratorError::EmptyCharset)
        );
        assert_eq!(
            WordGenerator::new(CharSet::Custom(&[0xC3, 0xA9])).err(),
            Some(GeneratorError::NonAsciiCharset)
        );
    }

    #[test]
    fn distribution_is_roughly_uniform() {
        let mut rng = Pcg32::with_seed(99);
        let mut counts = [0u32; 7];
        for _ in 0..70_000 {
            counts[rng.below(7) as usize] += 1;
        }
        for c in counts {
            assert!((9_000..11_000).contains(&c));
        }
    }

    #[test]
    fn rapid_construction_gets_distinct_seeds() {
        let mut a = WordGenerator::new(CharSet::All).unwrap();
        let mut b = WordGenerator::new(CharSet::All).unwrap();
        assert_ne!(a.generate(32), b.generate(32));
    }
}
