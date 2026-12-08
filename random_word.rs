use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const ALNUM: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
const ALL: &str = "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*()-_=+[]{}|;:,.<>?";

struct Rng(u64);

impl Rng {
    fn random() -> Self {
        Rng(RandomState::new().build_hasher().finish())
    }

    fn below(&mut self, bound: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) % bound as u64) as usize
    }

    fn word(&mut self, chars: &str, min: usize, max: usize) -> String {
        let len = min + self.below(max - min + 1);
        (0..len)
            .map(|_| chars.as_bytes()[self.below(chars.len())] as char)
            .collect()
    }
}

fn print_words(title: &str, mut rng: Rng, chars: &str, min: usize, max: usize) {
    println!("=== {title} ===");
    for _ in 0..6 {
        println!("{}", rng.word(chars, min, max));
    }
    println!();
}

fn main() {
    print_words("Fixed Length (Lowercase)", Rng::random(), LOWER, 6, 6);
    print_words("Variable Length (Alphanumeric)", Rng::random(), ALNUM, 4, 10);
    print_words("Fixed Seed / Reproducible (All chars)", Rng(42), ALL, 8, 8);
    print_words("Custom Charset", Rng::random(), "AEIOU01", 6, 6);
}
