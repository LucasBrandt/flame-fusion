mod r { pub fn u8(n: u8) -> u8 { n + 1 } pub fn u64(r: impl std::ops::RangeBounds<u64>) -> u64 { match r.end_bound() { std::ops::Bound::Excluded(x) => x.wrapping_mul(2), _ => u64::MAX } } pub fn char(c: char) -> char { c } pub fn f(x: u64) -> [u8; 8] { x.to_ne_bytes() } pub fn usize(x: usize) -> usize { x.checked_add(1).unwrap() } }
use r::*;
fn main() { println!("{} {} {} {:?} {}", r::u8(1), r::u64(0..5), r::char('x'), r::f(1), usize(3)); let y: u64 = 3; println!("{}", y.count_ones() + u8(5) as u32); }
