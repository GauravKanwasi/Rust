use rand::Rng;

const PRINTABLE_ASCII: std::ops::RangeInclusive<u8> = 32..=126;

fn main() {
    let code: u8 = rand::rng().random_range(PRINTABLE_ASCII);
    let ch = char::from(code);

    println!("Decimal   : {code}");
    println!("Hex       : 0x{code:02X}");
    println!("Binary    : {code:08b}");
    println!("Character : '{}'", ch.escape_debug());
}
