// Shifts, single bits, ranges that closures go over, and loops over what a filter leaves.
use std::panic::catch_unwind;
fn low(x: u64, i: usize) -> bool { x & (1 << i) != 0 }
fn sign(x: i32) -> bool { x & (1 << 31) != 0 }
fn bits(x: i8) -> Vec<i8> { (0..8).map(|i| (x >> i) & 1).collect() }
fn odd(xs: &[u32], lim: u32) -> u32 { let mut n = 0; for x in xs.iter().filter(|x| **x < lim) { n += x; } n }
fn shadow(xs: &[i32]) -> i32 { let x = 100; let mut n = 0; for y in xs.iter().filter(|&x| *x != 3) { n += y * x; if n > 2000 { break; } if n == 100 { continue; } } n + x }
fn ends(n: u8) -> Vec<u8> { (n..=255).filter(|&i| i % 2 == 1).map(|i| i - 1).collect() }
fn over(n: u8) -> u8 { (n..=255).map(|i| i + 1).last().unwrap() }
fn main() {
    println!("{} {} {} {}", low(5, 2), low(5, 1), low(1 << 63, 63), low(u64::MAX, 63));
    println!("{} {} {} {:?} {:?}", sign(-1), sign(1), sign(i32::MIN), bits(-3), bits(127));
    println!("{:?} {:?}", catch_unwind(|| low(1, 64)).is_err(), catch_unwind(|| over(250)).is_err());
    println!("{} {}", odd(&[1, 5, 9, 2], 6), shadow(&[1, 2, 3, 4, 30, 5]));
    println!("{:?} {}", ends(250), (3..6u8).rev().map(|i| 5 - i).fold(0, |a, b| a * 10 + b));
    let v = vec![4u8, 5, 6]; println!("{:?}", (0..v.len()).map(|i| v[i] as usize * i).collect::<Vec<_>>());
    println!("{:?}", (0..v.len()).filter(|&i| v[i] > 4).map(|i| v[v.len() - 1 - i]).collect::<Vec<_>>());
    let mut lim = 2; let mut out = vec![]; for x in (0..6).filter(move |x| *x > lim) { lim = 0; out.push(x + lim); } println!("{out:?} {lim}");
    let mut seen = 0; for x in (1..10).filter(|x| { seen += 1; x % 3 == 0 }) { out.push(x); } println!("{out:?} {seen}");
    for (i, c) in "abc".chars().enumerate() { let j = i + 1; print!("{j}{c} "); }
    for (i, c) in [7, 8, 9].iter().enumerate().rev().filter(|(i, _)| *i > 0).take(1) { print!("{}{c} ", i + 1); }
    for i in (0..=usize::MAX).rev().step_by(usize::MAX) { print!("{:?} ", i.checked_add(1)); }
    println!("{:?}", catch_unwind(|| { let mut n = 0; for (i, _) in (0..usize::MAX).enumerate().rev().take(1) { n = i + 2; } n }).is_err());
    println!("{:?} {:?}", 1u8.checked_shl(8), 3i32 << 30 >> 1); for k in [7u32, 8] { println!("{:?}", catch_unwind(|| (200u8 << k, 200u8 >> k)).ok()); }
    'a: for x in (0..9).filter(|x| x % 2 == 0) { for y in (x..9).filter(|y| y % 5 == 4) { if y == 9 - x { break 'a; } if x == 2 { continue 'a; } print!("{x}{y} "); } } println!();
}
