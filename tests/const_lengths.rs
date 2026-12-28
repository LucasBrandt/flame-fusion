// Array lengths that take some working out.
use std::mem::size_of;

const PTR: usize = size_of::<*const u8>();
const TAIL: usize = 16 - PTR * (PTR < 16) as usize;
const WORDS: &[&str] = &["a", "bc", "def"];

const fn gcd(a: usize, b: usize) -> usize {
    if b == 0 {
        return a;
    }
    gcd(b, a % b)
}

const fn bits(mut n: u32) -> usize {
    let mut count = 0;
    while n > 0 {
        count += (n & 1) as usize;
        n >>= 1;
    }
    count
}

#[repr(C)]
struct Head {
    tag: u8,
    len: u32,
    tail: [u8; TAIL],
}

trait Digits {
    const DIGITS: usize;
    type Buffer;
}

impl Digits for u64 {
    const DIGITS: usize = u64::MAX.ilog10() as usize + 1;
    type Buffer = [u8; Self::DIGITS];
}

struct Matrix<const R: usize, const C: usize> {
    cells: [[i32; C]; R],
}

impl<const R: usize, const C: usize> Matrix<R, C> {
    const SIZE: usize = R * C;
    fn zero() -> Self {
        Matrix { cells: [[0; C]; R] }
    }
}

fn split<const N: usize>(x: [u8; N]) -> (usize, usize) {
    (N / 2, N - N / 2)
}

fn main() {
    let a = [0u8; gcd(48, 36)];
    let b = [1u8; bits(0b1011_0110)];
    let c: [i32; WORDS.len()] = [1, 2, 3];
    let d: <u64 as Digits>::Buffer = [0; 20];
    println!("{} {} {} {}", a.len(), b.len(), c.len(), d.len());
    println!("{} {}", size_of::<Head>(), TAIL);
    let m = Matrix::<2, 3>::zero();
    println!("{} {} {}", m.cells.len(), m.cells[0].len(), Matrix::<2, 3>::SIZE);
    println!("{:?} {:?}", split([0; 7]), split([0; { 1 + 1 }]));
    let r = || -> Result<i32, std::num::ParseIntError> { Ok("4x".parse::<i32>()? + 1) }();
    println!("{:?}", r.is_err());
    let f = |s: &str| -> Result<_, String> {
        if s.is_empty() {
            return Err("empty".into());
        }
        Ok(s.len())
    };
    println!("{:?} {:?}", f(""), f("abc"));
}
