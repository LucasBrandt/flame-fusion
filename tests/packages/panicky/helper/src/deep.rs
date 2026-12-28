pub fn dig(n: u8) -> u8 {
    if n == 0 { n - 1 } else { dig(n - 1) }
}
