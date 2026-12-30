// exit: 101
use std::hash::{Hash, Hasher};
use std::collections::hash_map::DefaultHasher;
fn wrap(a: u64, n: u32) -> u64 { a.wrapping_mul(0x9e3779b97f4a7c15).rotate_left(n) ^ (a as u32 as u64) }
fn chunks(v: &mut [u8]) -> Vec<u8> {
    for c in v.chunks_exact_mut(3) { c.copy_from_slice(&[9, 8, 7]); }
    let mut it = v.chunks_exact_mut(4);
    while let Some(c) = it.next() { c[0] = c[3]; }
    let r = it.into_remainder();
    r.fill(1);
    v.rchunks_exact(3).remainder().to_vec()
}
#[derive(Debug, PartialEq, Clone)]
enum E { A(usize, u8), B }
fn at(t: &[u8; 256], b: u8, c: &u8) -> u8 { t[usize::from(b)] ^ t[usize::from(*c)] ^ t[usize::from(b >> 1) + 3] }
fn accum(a: u8, b: u8) -> u64 { (u64::from(a) << 58) | (u64::from(b) << 52) | u64::from(b > 3) | b as u64 }
fn count(n: usize) -> usize {
    let mut s = 0;
    for i in 0..n { s = i * 8 + 1; if i > 5 { break; } }
    for (i, c) in [7u8; 13].chunks_exact(4).enumerate() { s += i * 32 + c.len(); }
    s
}
fn back(n: usize) -> usize { let mut s = 0; for i in (0..n).rev() { s = i * 8; break; } s }
fn far(n: usize) -> usize { let mut s = 0; for i in (0..n).skip(n - 1) { s = i * 8; } s }
fn from(a: u64, b: u64) -> u64 { let mut s = 0; for i in a..=b { s = i + 1; } s }
fn read(b: impl AsRef<[u8]>, i: usize) -> u8 { b.as_ref()[i] }
fn main() {
    let mut table = [0u8; 256];
    for i in 0..=255u8 { table[usize::from(i)] = i.wrapping_mul(7); }
    println!("{} {}", at(&table, 200, &255), accum(255, 63));
    println!("{} {}", count(usize::MAX), from(3, 9));
    for f in [back as fn(usize) -> usize, far] { println!("{:?}", std::panic::catch_unwind(|| f(usize::MAX)).is_err()); }
    println!("{}", std::panic::catch_unwind(|| from(u64::MAX - 1, u64::MAX)).is_err());
    let mut text = "ab".repeat(300);
    let one = (read(&text, 1), read(&text, 599));
    text.replace_range(0..2, "xy");
    println!("{:?} {:?} {}", one, (read(&text, 1), read(&text, 0)), text.as_ptr() == text.as_bytes().as_ptr());
    let x = 0x0102030405060708u64;
    println!("{:?} {:?} {:?}", x.to_be_bytes(), (x as i32).to_le_bytes(), (-2i16).to_be_bytes());
    println!("{} {} {}", u64::from_be_bytes([1, 2, 3, 4, 5, 6, 7, 8]), i32::from_le_bytes([255; 4]), u16::from_be_bytes([1, 2]));
    println!("{:?} {}", 5u8.to_be_bytes(), u128::from_le_bytes(7u128.to_le_bytes()));
    let s = [1u8, 2, 3, 4, 5, 6, 7, 8, 9];
    let part: [u8; 4] = s[2..6].try_into().unwrap();
    println!("{} {}", u32::from_be_bytes(part), u32::from_ne_bytes(s[..4].try_into().unwrap()));
    println!("{} {} {}", 3u8.saturating_sub(5), 9usize.saturating_sub(2 + 3), 250u8.saturating_add(9));
    println!("{} {}", (-100i8).saturating_sub(100), 5i32.saturating_sub(-3));
    println!("{} {}", wrap(x, 7), wrap(u64::MAX, 64));
    println!("{} {} {}", (300u32 as u8), (-1i32 as u16), (-1i64 as u64));
    println!("{} {}", 0x80u8.rotate_left(1), (-128i8).rotate_right(3));
    let mut v: Vec<u8> = (0..23).collect();
    println!("{:?}", chunks(&mut v));
    v.truncate(20);
    v.truncate(100);
    v.resize(24, 5);
    v[4..8].fill(0);
    println!("{:?} {}", v, v.capacity() >= 24);
    let mut names = vec![String::from("a")];
    names.resize(3, "b".to_string());
    names[1].push('c');
    println!("{:?}", names);
    assert_eq!(v[..2], [9, 8]);
    assert_eq!(&v[..2], &vec![9u8, 8]);
    assert_ne!(Ok::<E, String>(E::A(1, 2)), Ok(E::B));
    assert_eq!(vec![(); 3], [(), (), ()]);
    assert_eq!(Some(1.5), Some(1.5));
    assert_eq!((1, "x", 'c', vec![Some("y".to_string())]), (1, "x", 'c', vec![Some("y".to_string())]));
    println!("{} {} {}", (1..=4).contains(&4), ('a'..'f').contains(&'f'), (..3u8).contains(&2));
    println!("{} {}", (4..1).contains(&2), (1.0..2.0).contains(&f64::NAN));
    let mut h = DefaultHasher::new();
    7u32.hash(&mut h); 8u128.hash(&mut h); (-3i8).hash(&mut h);
    println!("{}", h.finish());
    println!("{}", 5.clamp(1, 3));
    let r = std::panic::catch_unwind(|| { let n = std::hint::black_box(3); assert_eq!(E::A(1, 2), E::A(n, 2), "n is {}", n) });
    println!("{}", r.is_err());
    println!("{}", 7.clamp(std::hint::black_box(9), 2));
}
