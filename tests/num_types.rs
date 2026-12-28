// std::num's wrapper types: Wrapping, Saturating and NonZero.
use std::collections::{BTreeSet, HashMap};
use std::num::*;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Rng {
    state: Wrapping<u32>,
    step: Wrapping<u64>,
}

impl Rng {
    fn next(&mut self) -> u32 {
        self.state = self.state * Wrapping(1664525) + Wrapping(1013904223);
        self.step += 1;
        self.step += Wrapping(u64::MAX);
        (self.state >> 16).0
    }
}

fn mean<T: Copy + std::ops::Add<Output = T>>(xs: &[T]) -> T {
    let mut sum = xs[0];
    for x in &xs[1..] {
        sum = sum + *x;
    }
    sum
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy, PartialOrd, Ord)]
struct Id(NonZeroU32);

fn wrapping() {
    let mut r = Rng { state: Wrapping(7), ..Default::default() };
    println!("{:?} {r:?}", [r.next(), r.next(), r.next()]);
    let a = Wrapping(250u8);
    let b = Wrapping(10);
    println!("{} {} {} {} {} {}", a + b, b - a, a * b, a / b, a % b, -a);
    println!("{} {} {} {} {} {}", a & b, a | b, a ^ b, !a, a << 9, a >> 3);
    println!("{} {} {}", &a + &b, &a + b, a + &b);
    println!("{:?} {:>5} {:#x} {:08b} {:#?}", a, a, a, b, Some(a));
    let mut c = Wrapping(i32::MAX);
    c += 1;
    println!("{c} {}", c.reverse_bits());
    c -= Wrapping(1);
    c *= &Wrapping(2);
    c /= 2;
    c <<= 33;
    println!("{c:?} {} {} {:?}", c.0, c == Wrapping(-2), c.cmp(&Wrapping(5)));
    println!("{}", Wrapping(i8::MIN) / Wrapping(-1));
    println!("{} {}", [a, b, a].iter().sum::<Wrapping<u8>>(), vec![a, b].into_iter().product::<Wrapping<u8>>());
    println!("{}", mean(&[a, a, b]));
    let mut v = vec![Wrapping(3u8); 3];
    v[1] += 255;
    v.sort();
    println!("{v:?} {:?}", v.iter().map(|w| w.0 as u32).sum::<u32>());
    let Wrapping(inner) = a;
    println!("{inner} {}", Saturating(0x1234u16).swap_bytes().rotate_left(4).leading_zeros());
}

fn saturating() {
    let mut a = Saturating(250u8);
    println!("{} {} {} {}", a + Saturating(10), a - Saturating(251), a * Saturating(3), a / Saturating(3));
    a += 3;
    println!("{a} {a:?} {}", a.pow(2));
    a -= Saturating(255);
    println!("{a} {} {}", Saturating(i8::MIN).abs(), -Saturating(i8::MIN));
    println!("{} {}", Saturating(i32::MIN) / Saturating(-1), Saturating::<i32>::MAX);
}

fn non_zero() {
    let n = NonZeroU32::new(12).unwrap();
    println!("{n} {n:?} {:?} {} {:x} {:>4}", NonZeroU32::new(0), n.get(), n, n);
    println!("{:?} {:?} {} {}", n.checked_add(u32::MAX), n.checked_mul(n), n.saturating_pow(20), n.trailing_zeros());
    println!("{} {} {}", 100 / n, 100 % n, u32::from(n) + 1);
    println!("{} {} {}", u32::from(5u8), u32::from('a'), u32::from(true));
    println!("{:?} {:?} {:?} {:?}", "7".parse::<NonZeroU8>(), "0".parse::<NonZeroU8>(), "x".parse::<NonZeroI8>(), "256".parse::<NonZeroU8>().map_err(|e| e.to_string()));
    println!("{:?} {:?}", NonZeroU8::try_from(0), NonZeroU8::try_from(9));
    println!("{:?} {:?}", NonZeroU64::from(n), NonZeroU8::try_from(NonZeroU32::MAX));
    println!("{:?} {:?} {}", NonZeroU8::MIN, NonZeroI8::MIN, NonZeroU16::BITS);
    println!("{:?} {:?}", NonZeroI8::new(-128).unwrap().checked_abs(), -NonZeroI32::new(5).unwrap());
    println!("{:?} {:?}", NonZeroI8::new(-128).unwrap().unsigned_abs(), NonZero::new(-3i64).unwrap().is_negative());
    println!("{} {}", n | NonZeroU32::MIN, n | 3);
    let mut m = HashMap::new();
    m.insert(Id(n), "twelve");
    println!("{:?} {:?}", m.get(&Id(NonZeroU32::new(12).unwrap())), m);
    let s: BTreeSet<_> = [3u8, 1, 2].into_iter().filter_map(NonZeroU8::new).collect();
    println!("{s:?} {:?}", s.iter().map(|x| x.get()).max());
    println!("{} {}", size_of::<Option<NonZeroU32>>(), size_of::<Option<NonZero<u8>>>());
    match NonZeroU8::new(3) {
        Some(x) if x.get() > 2 => println!("big {x}"),
        Some(_) | None => println!("small"),
    }
    println!("{}", std::panic::catch_unwind(|| -NonZeroI8::new(-128).unwrap()).is_err());
}

fn main() {
    wrapping();
    saturating();
    non_zero();
}
