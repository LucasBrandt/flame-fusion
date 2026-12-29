use std::fmt::Debug;
struct S { a: i32 } const s: S = S { a: 1 }; static x: i32 = 2; const X: i32 = 3; const _HID: i32 = 4; const _: () = { assert!(X == 3) }; const é: i32 = 9;
const fn sq(n: usize) -> usize { let mut i = 0; let mut t = 0; while i < n { t += n; i += 1; } t }
struct Cfg { w: usize, h: (usize, u8), on: bool }
impl Cfg { const fn new(w: usize) -> Cfg { Cfg { w, h: (w * 2, 7), on: w > 3 } } const fn area(&self) -> usize { if self.on { self.w * self.h.0 } else { 0 } } const D: Cfg = Cfg::new(4); }
const TABLE: [u8; sq(3)] = { let mut t = [0u8; sq(3)]; let mut i = 0; while i < t.len() { t[i] = (i * i) as u8; i += 1; } t };
const SUM: usize = { let mut n = 0; let mut i = 0; loop { if i == TABLE.len() { break n; } n += TABLE[i] as usize; i += 1; } };
#[derive(Clone, Copy)] #[repr(u8)] enum K { A = 2, B, C = { 1 << 4 } }
const fn weight(k: K) -> usize { match k { K::A => 1, K::B | K::C => K::C as usize - 13 } }
fn len<T, const N: usize>(_: &[T; N]) -> usize { N }
struct Tag<const C: char, const B: bool, const N: i8>;
impl<const C: char, const B: bool, const N: i8> Tag<C, B, N> { fn show(&self) -> String { format!("{C:?} {} {:?} {}", B, C.to_ascii_uppercase(), N - 1) } const NEG: i8 = -N; }
fn pick<const B: bool>() -> impl Debug { if B { "yes" } else { "no" } }
fn wide<const N: u64>() -> u64 { N.count_ones() as u64 + N }
const NEXT: fn(i32) -> i32 = |n| n + 1; static OPS: [fn(i32) -> i32; 2] = [NEXT, dbl]; fn dbl(n: i32) -> i32 { n * 2 }
fn main() {
    println!("{} {} {} {} {}", s.a, x, X, _HID, é);
    println!("{} {} {}", len(&[0; Cfg::D.area()]), len(&[0u8; Cfg::new(5).h.0]), len(&["x"; weight(K::B) + weight(K::A)]));
    println!("{TABLE:?} {SUM} {}", len(&[(); 300u16 as u8 as usize]));
    println!("{} {}", Tag::<'x', true, -3>.show(), Tag::<'x', true, -3>::NEG);
    println!("{:?} {:?} {}", pick::<true>(), pick::<{ X > 5 }>(), wide::<{ u32::MAX as u64 + 1 }>());
    println!("{} {} {}", NEXT(4), OPS[1](5), OPS.iter().map(|f| f(1)).sum::<i32>());
}
