use std::ops::RangeInclusive;

const PRINTABLE_ASCII: RangeInclusive<u8> = b' '..=b'~';

fn main() {
    let code = rand::random_range(PRINTABLE_ASCII);
    let ch = char::from(code);

    println!("Decimal   : {code}");
    println!("Hex       : 0x{code:02X}");
    println!("Octal     : 0o{code:03o}");
    println!("Binary    : 0b{code:08b}");
    println!("Character : '{ch}'");
}
