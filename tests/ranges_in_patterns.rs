// Constants that are ranges as patterns; ranges stepped through; UTF-16 counted; lists that iterators have left.
use std::num::{NonZero, Saturating};
use std::ops::{Range, RangeInclusive};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
const R: Range<usize> = 0..10;
const I: RangeInclusive<i32> = 1..=5;
fn main() {
    println!("{} {}", matches!(0..10, R), matches!(1..10, R));
    match (1..=5, 3) { (I, n) => println!("same {n}"), _ => println!("other") }
    let mut r = 10..;
    println!("{:?} {}", r.nth(2), r == (13..));
    let mut r = 254..=255u8;
    println!("{:?} {:?} {:?} {} {} {:?}", r.next(), r.next(), r.next(), r.contains(&255), r.contains(&0), r);
    for s in ["", "123", "\u{101234}a", "aé€"] {
        let mut it = s.encode_utf16();
        print!("{:?}", it.size_hint());
        while it.next().is_some() { print!(" {:?}", it.size_hint()); }
        println!();
    }
    let xs = [1, 2, 3];
    let mut it = xs.iter();
    it.next();
    let left: &[i32] = it.as_ref();
    println!("{left:?}");
    println!("{:?}", [Saturating(200u8), Saturating(100)].iter().sum::<Saturating<u8>>());
    let n: u32 = NonZero::new(7).unwrap().into();
    println!("{n} {:?} {:?}", <Box<str>>::from("x"), <std::rc::Rc<[i32]>>::from(vec![1]));
    let (a, b) = (Ipv4Addr::new(1, 2, 3, 4), Ipv4Addr::new(1, 2, 3, 5));
    println!("{} {} {}", a < IpAddr::V4(b), IpAddr::V4(b) < a, a < IpAddr::V6(Ipv6Addr::LOCALHOST));
}
