use std::{fmt::Display, io::Read};

#[inline]
pub fn read() -> String {
    let mut buffer = String::new();
    let _ = std::io::stdin().read_to_string(&mut buffer);
    buffer
}

#[inline]
pub fn read_raw() -> Vec<u8> {
    let mut buffer = Vec::new();
    let _ = std::io::stdin().read_to_end(&mut buffer);
    buffer
}

#[inline]
pub fn output(p1: impl Display, p2: impl Display) {
    println!("p1: {p1}");
    println!("p2: {p2}");
}
