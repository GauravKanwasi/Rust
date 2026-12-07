use std::collections::hash_map::RandomState;
use std::fmt;
use std::hash::{BuildHasher, Hasher};

fn splitmix64(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn entropy_seed() -> u64 {
    let a = RandomState::new().build_hasher().finish();
    let b = RandomState::new().build_hasher().finish();
    splitmix64(a ^ splitmix64(b))
}

#[derive(Debug, Clone)]
struct Pcg32 {
    state: u64,
    inc: u64,
}

impl Pcg32 {
    const MULTIPLIER: u64 = 6_364_136_223_846_793_005;

    fn from_entropy() -> Self {
        Self::with_seed(entropy_seed())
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GeneratorError {
    EmptyCharset,
    NonAsciiCharset,
    CharsetTooLarge,
    InvalidRange { min: usize, max: usize },
    RangeTooLarge,
}

impl fmt::Display for GeneratorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyCharset => write!(f, "character set must not be empty"),
            Self::NonAsciiCharset => write!(f, "character set must contain only ASCII bytes"),
            Self::CharsetTooLarge => write!(f, "character set is too large"),
            Self::InvalidRange { min, max } => {
                write!(f, "invalid length range: min {min} exceeds max {max}")
            }
            Self::RangeTooLarge => write!(f, "length range is too large"),
        }
    }
}

impl std::error::Error for GeneratorError {}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Alphabet {
    bytes: Vec<u8>,
}

impl Alphabet {
    const LOWER: &'static [u8] = b"abcdefghijklmnopqrstuvwxyz";
    const UPPER: &'static [u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    const DIGITS: &'static [u8] = b"0123456789";
    const SYMBOLS: &'static [u8] = b"!@#$%^&*()-_=+[]{}|;:,.<>?";

    fn new(bytes: impl AsRef<[u8]>) -> Result<Self, GeneratorError> {
        let bytes = bytes.as_ref();
        if bytes.is_empty() {
            Err(GeneratorError::EmptyCharset)
        } else if !bytes.is_ascii() {
            Err(GeneratorError::NonAsciiCharset)
        } else if u32::try_from(bytes.len()).is_err() {
            Err(GeneratorError::CharsetTooLarge)
        } else {
            Ok(Self {
                bytes: bytes.to_vec(),
            })
        }
    }

    fn from_parts(parts: &[&[u8]]) -> Self {
        Self {
            bytes: parts.concat(),
        }
    }

    fn lowercase() -> Self {
        Self::from_parts(&[Self::LOWER])
    }

    fn uppercase() -> Self {
        Self::from_parts(&[Self::UPPER])
    }

    fn digits() -> Self {
        Self::from_parts(&[Self::DIGITS])
    }

    fn symbols() -> Self {
        Self::from_parts(&[Self::SYMBOLS])
    }

    fn alphanumeric() -> Self {
        Self::from_parts(&[Self::LOWER, Self::UPPER, Self::DIGITS])
    }

    fn all() -> Self {
        Self::from_parts(&[Self::LOWER, Self::UPPER, Self::DIGITS, Self::SYMBOLS])
    }

    fn len(&self) -> u32 {
        self.bytes.len() as u32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Length {
    min: usize,
    span: u32,
}

impl Length {
    fn fixed(len: usize) -> Self {
        Self { min: len, span: 1 }
    }

    fn between(min: usize, max: usize) -> Result<Self, GeneratorError> {
        if min > max {
            return Err(GeneratorError::InvalidRange { min, max });
        }
        let span = (max - min)
            .checked_add(1)
            .and_then(|s| u32::try_from(s).ok())
            .ok_or(GeneratorError::RangeTooLarge)?;
        Ok(Self { min, span })
    }

    fn sample(self, rng: &mut Pcg32) -> usize {
        if self.span == 1 {
            self.min
        } else {
            self.min + rng.below(self.span) as usize
        }
    }
}

#[derive(Debug, Clone)]
struct WordGenerator {
    rng: Pcg32,
    alphabet: Alphabet,
}

impl WordGenerator {
    fn new(alphabet: Alphabet) -> Self {
        Self {
            rng: Pcg32::from_entropy(),
            alphabet,
        }
    }

    fn with_seed(seed: u64, alphabet: Alphabet) -> Self {
        Self {
            rng: Pcg32::with_seed(seed),
            alphabet,
        }
    }

    fn word_into(&mut self, length: usize, out: &mut String) {
        out.reserve(length);
        let len = self.alphabet.len();
        for _ in 0..length {
            let idx = self.rng.below(len) as usize;
            out.push(char::from(self.alphabet.bytes[idx]));
        }
    }

    fn word(&mut self, length: Length) -> String {
        let n = length.sample(&mut self.rng);
        let mut word = String::with_capacity(n);
        self.word_into(n, &mut word);
        word
    }

    fn words(&mut self, length: Length) -> impl Iterator<Item = String> + '_ {
        std::iter::repeat_with(move || self.word(length))
    }
}

fn print_section(title: &str, words: impl IntoIterator<Item = String>) {
    println!("=== {title} ===");
    for word in words {
        println!("{word}");
    }
    println!();
}

fn main() -> Result<(), GeneratorError> {
    let mut generator = WordGenerator::new(Alphabet::lowercase());
    print_section(
        "Fixed Length (Lowercase)",
        generator.words(Length::fixed(6)).take(6),
    );

    let mut generator = WordGenerator::new(Alphabet::alphanumeric());
    print_section(
        "Variable Length (Alphanumeric)",
        generator.words(Length::between(4, 10)?).take(6),
    );

    let mut generator = WordGenerator::with_seed(42, Alphabet::all());
    print_section(
        "Fixed Seed / Reproducible (All chars)",
        generator.words(Length::fixed(8)).take(6),
    );

    let mut generator = WordGenerator::new(Alphabet::new("AEIOU01")?);
    print_section(
        "Custom Charset",
        generator.words(Length::fixed(6)).take(6),
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn batch(g: &mut WordGenerator, count: usize, len: usize) -> Vec<String> {
        g.words(Length::fixed(len)).take(count).collect()
    }

    #[test]
    fn same_seed_is_reproducible() {
        let mut a = WordGenerator::with_seed(7, Alphabet::all());
        let mut b = WordGenerator::with_seed(7, Alphabet::all());
        assert_eq!(batch(&mut a, 10, 12), batch(&mut b, 10, 12));
    }

    #[test]
    fn different_seeds_differ() {
        let mut a = WordGenerator::with_seed(1, Alphabet::all());
        let mut b = WordGenerator::with_seed(2, Alphabet::all());
        assert_ne!(batch(&mut a, 1, 32), batch(&mut b, 1, 32));
    }

    #[test]
    fn fixed_length_and_charset_respected() {
        let mut g = WordGenerator::new(Alphabet::digits());
        let word = g.word(Length::fixed(50));
        assert_eq!(word.len(), 50);
        assert!(word.bytes().all(|b| b.is_ascii_digit()));
    }

    #[test]
    fn variable_length_is_inclusive() {
        let mut g = WordGenerator::with_seed(3, Alphabet::lowercase());
        let length = Length::between(2, 4).unwrap();
        let mut seen_min = false;
        let mut seen_max = false;
        for word in g.words(length).take(1000) {
            assert!((2..=4).contains(&word.len()));
            seen_min |= word.len() == 2;
            seen_max |= word.len() == 4;
        }
        assert!(seen_min && seen_max);
    }

    #[test]
    fn zero_length_is_empty() {
        let mut g = WordGenerator::new(Alphabet::lowercase());
        assert!(g.word(Length::fixed(0)).is_empty());
    }

    #[test]
    fn invalid_alphabets_rejected() {
        assert_eq!(
            Alphabet::new(b"").unwrap_err(),
            GeneratorError::EmptyCharset
        );
        assert_eq!(
            Alphabet::new([0xC3u8, 0xA9]).unwrap_err(),
            GeneratorError::NonAsciiCharset
        );
    }

    #[test]
    fn invalid_ranges_rejected() {
        assert_eq!(
            Length::between(5, 2).unwrap_err(),
            GeneratorError::InvalidRange { min: 5, max: 2 }
        );
        assert_eq!(
            Length::between(0, usize::MAX).unwrap_err(),
            GeneratorError::RangeTooLarge
        );
    }

    #[test]
    fn owned_custom_alphabet_is_used() {
        let alphabet = Alphabet::new(String::from("xyz")).unwrap();
        let mut g = WordGenerator::with_seed(11, alphabet);
        let word = g.word(Length::fixed(200));
        assert!(word.chars().all(|c| "xyz".contains(c)));
        assert!(word.contains('x') && word.contains('y') && word.contains('z'));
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
        let mut a = WordGenerator::new(Alphabet::all());
        let mut b = WordGenerator::new(Alphabet::all());
        assert_ne!(batch(&mut a, 1, 32), batch(&mut b, 1, 32));
    }
}
