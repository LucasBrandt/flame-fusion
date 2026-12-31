type Two = fn(#[allow(unused)] a: i32, #[cfg(any())] b: String, c: i32) -> i32;
fn sub(#[cfg(any())] x: u8, a: i32, b: i32) -> i32 { a - b }
struct S;
impl S {
    fn me(#[allow(unused_mut)] mut self) -> Self { self = S; self }
    fn at(#[deny(unused)] &self, #[cfg(any())] n: u8, m: u8) -> u8 { m }
    fn m(#[deny(unused)] self: &mut Self) -> u8 { 1 }
}
fn main() {
    let f: Two = sub;
    println!("{} {} {}", f(5, 3), S.me().at(4), S.m());
    let c = |#[cfg(any())] z: u8, #[allow(unused)] q: u8, #[cfg(any())] w: Never| q + 1;
    println!("{} {}", c(1), lengths());
}
fn lengths() -> usize { let a: [u8; (_)] = [1; 3]; let b: [u8; 4] = [2; ((_))]; a.len() * b.len() }
