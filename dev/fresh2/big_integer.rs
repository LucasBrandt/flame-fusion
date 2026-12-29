//! Arbitrary precision signed integers in base 2^32, with operators on references.

use std::cmp::Ordering;
use std::fmt;
use std::iter::{Product, Sum};
use std::ops::*;
use std::str::FromStr;

#[derive(Clone, PartialEq, Eq, Hash, Default)]
pub struct BigInt {
    negative: bool,
    /// little endian, no leading zeros; zero is the empty vector
    limbs: Vec<u32>,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum ParseBigIntError {
    Empty,
    InvalidDigit { index: usize, digit: char },
}

fn trim(v: &mut Vec<u32>) {
    while let Some(&0) = v.last() {
        v.pop();
    }
}

fn cmp_mag(a: &[u32], b: &[u32]) -> Ordering {
    a.len().cmp(&b.len()).then_with(|| a.iter().rev().cmp(b.iter().rev()))
}

fn add_mag(a: &[u32], b: &[u32]) -> Vec<u32> {
    let (long, short) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let mut out = Vec::with_capacity(long.len() + 1);
    let mut carry = false;
    for (i, &x) in long.iter().enumerate() {
        let y = short.get(i).copied().unwrap_or(0);
        let (s, c1) = x.overflowing_add(y);
        let (s, c2) = s.overflowing_add(carry as u32);
        out.push(s);
        carry = c1 | c2;
    }
    if carry {
        out.push(1);
    }
    out
}

fn sub_mag(a: &[u32], b: &[u32]) -> Vec<u32> {
    let mut out = a.to_vec();
    let mut borrow = 0i64;
    for (i, limb) in out.iter_mut().enumerate() {
        let d = *limb as i64 - b.get(i).map_or(0, |&y| y as i64) + borrow;
        *limb = d as u32;
        borrow = d >> 32;
    }
    trim(&mut out);
    out
}

fn mul_mag(a: &[u32], b: &[u32]) -> Vec<u32> {
    if a.len() >= 24 && b.len() >= 24 {
        return karatsuba(a, b);
    }
    let mut out = vec![0u32; a.len() + b.len()];
    for (i, &x) in a.iter().enumerate() {
        let mut carry = 0u64;
        for (j, &y) in b.iter().enumerate() {
            let t = u64::from(x) * u64::from(y) + u64::from(out[i + j]) + carry;
            out[i + j] = t as u32;
            carry = t >> 32;
        }
        out[i + b.len()] = carry as u32;
    }
    trim(&mut out);
    out
}

fn karatsuba(a: &[u32], b: &[u32]) -> Vec<u32> {
    let half = a.len().max(b.len()).div_ceil(2);
    let split = |v: &[u32]| -> (Vec<u32>, Vec<u32>) {
        let (lo, hi) = v.split_at(half.min(v.len()));
        let mut lo = lo.to_vec();
        trim(&mut lo);
        (lo, hi.to_vec())
    };
    let ((a0, a1), (b0, b1)) = (split(a), split(b));
    let z0 = mul_mag(&a0, &b0);
    let z2 = mul_mag(&a1, &b1);
    let z1 = sub_mag(&sub_mag(&mul_mag(&add_mag(&a0, &a1), &add_mag(&b0, &b1)), &z0), &z2);
    let shift = |mut v: Vec<u32>, n: usize| {
        if !v.is_empty() {
            v.splice(0..0, std::iter::repeat(0).take(n));
        }
        v
    };
    add_mag(&add_mag(&z0, &shift(z1, half)), &shift(z2, 2 * half))
}

fn divrem_small(a: &[u32], d: u32) -> (Vec<u32>, u32) {
    let mut rem = 0u64;
    let mut q: Vec<u32> = a
        .iter()
        .rev()
        .map(|&x| {
            let cur = rem << 32 | x as u64;
            rem = cur % d as u64;
            (cur / d as u64) as u32
        })
        .collect();
    q.reverse();
    trim(&mut q);
    (q, rem as u32)
}

/// Knuth's algorithm D.
fn divrem_mag(a: &[u32], b: &[u32]) -> (Vec<u32>, Vec<u32>) {
    if cmp_mag(a, b).is_lt() {
        return (vec![], a.to_vec());
    }
    if let [d] = *b {
        let (q, r) = divrem_small(a, d);
        return (q, if r == 0 { vec![] } else { vec![r] });
    }
    let s = b[b.len() - 1].leading_zeros();
    let v = shl_mag(b, s as usize);
    let mut u = shl_mag(a, s as usize);
    u.resize(a.len() + 1, 0);
    let n = v.len();
    let mut q = vec![0u32; u.len() - n];
    let (v1, v2) = (v[n - 1] as u64, v[n - 2] as u64);
    for j in (0..q.len()).rev() {
        let num = (u[j + n] as u64) << 32 | u[j + n - 1] as u64;
        let mut qhat = num / v1;
        let mut rhat = num % v1;
        while qhat >> 32 != 0 || qhat * v2 > (rhat << 32 | u[j + n - 2] as u64) {
            qhat -= 1;
            rhat += v1;
            if rhat >> 32 != 0 {
                break;
            }
        }
        let mut borrow = 0i64;
        let mut carry = 0u64;
        for i in 0..n {
            let p = qhat * v[i] as u64 + carry;
            carry = p >> 32;
            let t = u[i + j] as i64 - borrow - (p & 0xffff_ffff) as i64;
            u[i + j] = t as u32;
            borrow = i64::from(t < 0);
        }
        let t = u[j + n] as i64 - borrow - carry as i64;
        u[j + n] = t as u32;
        if t < 0 {
            qhat -= 1;
            let mut carry = 0u64;
            for i in 0..n {
                let t = u[i + j] as u64 + v[i] as u64 + carry;
                u[i + j] = t as u32;
                carry = t >> 32;
            }
            u[j + n] = u[j + n].wrapping_add(carry as u32);
        }
        q[j] = qhat as u32;
    }
    trim(&mut q);
    trim(&mut u);
    (q, shr_mag(&u, s as usize))
}

fn shl_mag(a: &[u32], n: usize) -> Vec<u32> {
    if a.is_empty() {
        return vec![];
    }
    let (words, bits) = (n / 32, n % 32);
    let mut out = vec![0; words];
    let mut carry = 0;
    for &x in a {
        out.push(x << bits | carry);
        carry = if bits == 0 { 0 } else { x >> (32 - bits) };
    }
    if carry != 0 {
        out.push(carry);
    }
    out
}

fn shr_mag(a: &[u32], n: usize) -> Vec<u32> {
    let (words, bits) = (n / 32, n as u32 % 32);
    let mut out: Vec<u32> = a
        .iter()
        .enumerate()
        .skip(words)
        .map(|(i, &x)| x >> bits | a.get(i + 1).map_or(0, |&h| h.checked_shl(32 - bits).unwrap_or(0)))
        .collect();
    trim(&mut out);
    out
}

impl BigInt {
    fn from_parts(negative: bool, limbs: Vec<u32>) -> Self {
        BigInt { negative: negative && !limbs.is_empty(), limbs }
    }
    pub fn is_zero(&self) -> bool {
        self.limbs.is_empty()
    }
    pub fn bits(&self) -> usize {
        self.limbs.last().map_or(0, |l| self.limbs.len() * 32 - l.leading_zeros() as usize)
    }
    pub fn div_rem(&self, d: &BigInt) -> (BigInt, BigInt) {
        assert!(!d.is_zero(), "attempt to divide {self} by zero");
        let (q, r) = divrem_mag(&self.limbs, &d.limbs);
        (Self::from_parts(self.negative != d.negative, q), Self::from_parts(self.negative, r))
    }
    pub fn pow(&self, mut e: u32) -> BigInt {
        let mut base = self.clone();
        let mut acc = BigInt::from(1);
        while e > 0 {
            if e & 1 == 1 {
                acc = &acc * &base;
            }
            base = &base * &base;
            e >>= 1;
        }
        acc
    }
    pub fn mod_pow(&self, e: &BigInt, m: &BigInt) -> BigInt {
        let mut acc = BigInt::from(1);
        for i in (0..e.bits()).rev() {
            acc = &(&acc * &acc) % m;
            if e.limbs[i / 32] >> (i % 32) & 1 == 1 {
                acc = &(&acc * self) % m;
            }
        }
        acc
    }
    pub fn gcd(a: &BigInt, b: &BigInt) -> BigInt {
        let (mut a, mut b) = (a.clone(), b.clone());
        while !b.is_zero() {
            (a, b) = (b.clone(), a % b);
        }
        a.negative = false;
        a
    }
    pub fn isqrt(&self) -> BigInt {
        let mut x = BigInt::from(1) << (self.bits() / 2 + 1);
        loop {
            let y = (&x + &(self / &x)) >> 1;
            if y >= x {
                return x;
            }
            x = y;
        }
    }
}

macro_rules! from_prim {
    ($($t:ty)*) => {$(
        impl From<$t> for BigInt {
            #[allow(unused_comparisons)]
            fn from(v: $t) -> Self {
                let mut m = (v as i128).unsigned_abs();
                let mut limbs = vec![];
                while m > 0 {
                    limbs.push(m as u32);
                    m >>= 32;
                }
                BigInt::from_parts(v < 0, limbs)
            }
        }
    )*};
}
from_prim!(i32 u32 i64 u64 usize);

impl<'a> Add<&'a BigInt> for &BigInt {
    type Output = BigInt;
    fn add(self, o: &'a BigInt) -> BigInt {
        if self.negative == o.negative {
            return BigInt::from_parts(self.negative, add_mag(&self.limbs, &o.limbs));
        }
        match cmp_mag(&self.limbs, &o.limbs) {
            Ordering::Equal => BigInt::default(),
            Ordering::Greater => BigInt::from_parts(self.negative, sub_mag(&self.limbs, &o.limbs)),
            Ordering::Less => BigInt::from_parts(o.negative, sub_mag(&o.limbs, &self.limbs)),
        }
    }
}
impl Neg for BigInt {
    type Output = BigInt;
    fn neg(self) -> BigInt {
        BigInt::from_parts(!self.negative, self.limbs)
    }
}
impl Sub for &BigInt {
    type Output = BigInt;
    fn sub(self, o: &BigInt) -> BigInt {
        self + &-o.clone()
    }
}
impl Mul for &BigInt {
    type Output = BigInt;
    fn mul(self, o: &BigInt) -> BigInt {
        BigInt::from_parts(self.negative ^ o.negative, mul_mag(&self.limbs, &o.limbs))
    }
}
impl Div for &BigInt {
    type Output = BigInt;
    fn div(self, o: &BigInt) -> BigInt {
        self.div_rem(o).0
    }
}
impl Rem for &BigInt {
    type Output = BigInt;
    fn rem(self, o: &BigInt) -> BigInt {
        self.div_rem(o).1
    }
}

macro_rules! forward_owned {
    ($($tr:ident::$f:ident),*) => {$(
        impl $tr<BigInt> for BigInt { type Output = BigInt; fn $f(self, o: BigInt) -> BigInt { (&self).$f(&o) } }
        impl $tr<&BigInt> for BigInt { type Output = BigInt; fn $f(self, o: &BigInt) -> BigInt { (&self).$f(o) } }
    )*};
}
forward_owned!(Add::add, Sub::sub, Mul::mul, Div::div, Rem::rem);

impl Shl<usize> for BigInt {
    type Output = BigInt;
    fn shl(self, n: usize) -> BigInt {
        BigInt::from_parts(self.negative, shl_mag(&self.limbs, n))
    }
}
impl Shr<usize> for BigInt {
    type Output = BigInt;
    fn shr(self, n: usize) -> BigInt {
        BigInt::from_parts(self.negative, shr_mag(&self.limbs, n))
    }
}
impl PartialOrd for BigInt {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for BigInt {
    fn cmp(&self, o: &Self) -> Ordering {
        match (self.negative, o.negative) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => cmp_mag(&self.limbs, &o.limbs),
            (true, true) => cmp_mag(&o.limbs, &self.limbs),
        }
    }
}
impl Product for BigInt {
    fn product<I: Iterator<Item = BigInt>>(it: I) -> BigInt {
        it.fold(BigInt::from(1), |a, b| a * b)
    }
}
impl<'a> Sum<&'a BigInt> for BigInt {
    fn sum<I: Iterator<Item = &'a BigInt>>(it: I) -> BigInt {
        it.fold(BigInt::default(), |a, b| a + b)
    }
}

impl fmt::Display for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut parts = vec![];
        let mut cur = self.limbs.clone();
        while !cur.is_empty() {
            let (q, r) = divrem_small(&cur, 1_000_000_000);
            parts.push(r);
            cur = q;
        }
        let mut s = parts.pop().unwrap_or(0).to_string();
        for p in parts.iter().rev() {
            s += &format!("{p:09}");
        }
        f.pad_integral(!self.negative, "", &s)
    }
}
impl fmt::Debug for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}
impl fmt::LowerHex for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut s = String::new();
        for (i, l) in self.limbs.iter().rev().enumerate() {
            s += &if i == 0 { format!("{l:x}") } else { format!("{l:08x}") };
        }
        f.pad_integral(!self.negative, "0x", if s.is_empty() { "0" } else { &s })
    }
}

impl FromStr for BigInt {
    type Err = ParseBigIntError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (neg, body) = s.strip_prefix('-').map_or((false, s), |r| (true, r));
        if body.is_empty() {
            return Err(ParseBigIntError::Empty);
        }
        let mut limbs: Vec<u32> = vec![];
        for (index, digit) in body.char_indices() {
            let d = digit.to_digit(10).ok_or(ParseBigIntError::InvalidDigit { index: index + neg as usize, digit })?;
            let mut carry = d as u64;
            for l in &mut limbs {
                let t = *l as u64 * 10 + carry;
                *l = t as u32;
                carry = t >> 32;
            }
            if carry > 0 {
                limbs.push(carry as u32);
            }
        }
        Ok(BigInt::from_parts(neg, limbs))
    }
}

fn main() -> Result<(), ParseBigIntError> {
    let f50: BigInt = (1..=50u32).map(BigInt::from).product();
    println!("50! = {f50}");
    println!("    = {f50:#x} ({} bits)", f50.bits());

    let (mut a, mut b) = (BigInt::default(), BigInt::from(1));
    for _ in 0..300 {
        (a, b) = (b.clone(), a + &b);
    }
    println!("fib 300 = {a}");

    let x: BigInt = "-123456789012345678901234567890".parse()?;
    let y: BigInt = "987654321098765432109".parse()?;
    println!("{} {} {}", &x + &y, &x - &y, &x * &y);
    let (q, r) = x.div_rem(&y);
    println!("{q} r {r}; back {}", &(&q * &y) + &r == x);
    println!("[{x:>40}] [{y:<30}] [{y:+030}]");
    println!("{:?}", ["", "-", "12a4", "-x"].map(|s| s.parse::<BigInt>().unwrap_err()));

    let big = BigInt::from(3).pow(2000);
    let sq = &big * &big;
    println!("3^4000 has {} digits, sqrt ok {}", sq.to_string().len(), sq.isqrt() == big);
    println!("remainder {}", &sq % &(BigInt::from(10u64).pow(30) + BigInt::from(57)));
    println!("sqrt 2: {}", (BigInt::from(2) * BigInt::from(10).pow(100)).isqrt());

    let m = BigInt::from(2).pow(127) - BigInt::from(1);
    println!("2^(m-1) mod m = {}", BigInt::from(2).mod_pow(&(&m - &BigInt::from(1)), &m));
    println!("gcd {}", BigInt::gcd(&(BigInt::from(2).pow(60) * f50.clone()), &(x.clone() * &y)));

    let mut v = vec![y.clone(), x.clone(), BigInt::default(), -y.clone(), BigInt::from(-1), BigInt::from(u64::MAX)];
    v.sort();
    println!("{v:?} sum {}", v.iter().sum::<BigInt>());
    println!("{}", v.iter().max().unwrap() >> 13usize == v[5].clone() >> 13);
    let _ = &x / &BigInt::default();
    Ok(())
}
impl Shr<usize> for &BigInt {
    type Output = BigInt;
    fn shr(self, n: usize) -> BigInt {
        self.clone() >> n
    }
}
