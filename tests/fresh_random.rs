// exit: 101
//! Seeded random numbers, distributions as traits, and the statistics to check them.

use std::collections::BTreeMap;
use std::fmt::{self, Display};
use std::iter::FusedIterator;
use std::marker::PhantomData;
use std::ops::{Bound, Range, RangeBounds, RangeInclusive};

pub trait Rng {
    fn next_u64(&mut self) -> u64;

    fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }
    fn random<T: Standard>(&mut self) -> T
    where
        Self: Sized,
    {
        T::sample(self)
    }
    fn below(&mut self, n: u64) -> u64 {
        // Lemire's method without modulo bias
        let mut m = self.next_u64() as u128 * n as u128;
        if (m as u64) < n {
            let t = n.wrapping_neg() % n;
            while (m as u64) < t {
                m = self.next_u64() as u128 * n as u128;
            }
        }
        (m >> 64) as u64
    }
    fn range<T: Uniform>(&mut self, r: impl RangeBounds<T>) -> T
    where
        Self: Sized,
    {
        T::between(self, r)
    }
    fn shuffle<T>(&mut self, items: &mut [T])
    where
        Self: Sized,
    {
        for i in (1..items.len()).rev() {
            let j = self.below(i as u64 + 1) as usize;
            items.swap(i, j);
        }
    }
    fn choose<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T>
    where
        Self: Sized,
    {
        match items.len() {
            0 => None,
            n => items.get(self.below(n as u64) as usize),
        }
    }
}

impl<R: Rng + ?Sized> Rng for &mut R {
    fn next_u64(&mut self) -> u64 {
        (**self).next_u64()
    }
}

pub struct SplitMix(u64);
impl Rng for SplitMix {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Xoshiro([u64; 4]);
impl Xoshiro {
    pub fn seed(s: u64) -> Self {
        let mut sm = SplitMix(s);
        Xoshiro([(); 4].map(|_| sm.next_u64()))
    }
    pub fn jump(&mut self) {
        const JUMP: [u64; 4] = [0x180ec6d33cfd0aba, 0xd5a61266f0c9392c, 0xa9582618e03fc9aa, 0x39abdc4529b1661c];
        let mut s = [0; 4];
        for j in JUMP {
            for b in 0..64 {
                if j & 1 << b != 0 {
                    s.iter_mut().zip(&self.0).for_each(|(a, b)| *a ^= b);
                }
                self.next_u64();
            }
        }
        self.0 = s;
    }
}
impl Rng for Xoshiro {
    fn next_u64(&mut self) -> u64 {
        let s = &mut self.0;
        let result = s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        result
    }
}

pub struct Pcg {
    state: u64,
    inc: u64,
}
impl Rng for Pcg {
    fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(6364136223846793005).wrapping_add(self.inc | 1);
        let x = (((old >> 18) ^ old) >> 27) as u32;
        x.rotate_right((old >> 59) as u32)
    }
    fn next_u64(&mut self) -> u64 {
        (self.next_u32() as u64) << 32 | self.next_u32() as u64
    }
}

pub trait Standard: Sized {
    fn sample<R: Rng>(rng: &mut R) -> Self;
}
macro_rules! standard_int {
    ($($t:ty),*) => { $(impl Standard for $t { fn sample<R: Rng>(rng: &mut R) -> Self { rng.next_u64() as $t } })* };
}
standard_int!(u8, u16, u32, u64, i8, i32, i64);
impl Standard for bool {
    fn sample<R: Rng>(rng: &mut R) -> bool {
        rng.next_u64() >> 63 == 1
    }
}
impl Standard for f64 {
    fn sample<R: Rng>(rng: &mut R) -> f64 {
        (rng.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}
impl<A: Standard, B: Standard> Standard for (A, B) {
    fn sample<R: Rng>(rng: &mut R) -> Self {
        (rng.random(), rng.random())
    }
}
impl<T: Standard, const N: usize> Standard for [T; N] {
    fn sample<R: Rng>(rng: &mut R) -> Self {
        std::array::from_fn(|_| T::sample(rng))
    }
}

pub trait Uniform: Sized {
    fn between<R: Rng>(rng: &mut R, r: impl RangeBounds<Self>) -> Self;
}
macro_rules! uniform_int {
    ($($t:ident)*) => {$(
        impl Uniform for $t {
            fn between<R: Rng>(rng: &mut R, r: impl RangeBounds<$t>) -> $t {
                let lo = match r.start_bound() { Bound::Included(&x) => x as i128, Bound::Excluded(&x) => x as i128 + 1, Bound::Unbounded => $t::MIN as i128 };
                let hi = match r.end_bound() { Bound::Included(&x) => x as i128, Bound::Excluded(&x) => x as i128 - 1, Bound::Unbounded => $t::MAX as i128 };
                assert!(lo <= hi, "empty range");
                (lo + rng.below((hi - lo + 1) as u64) as i128) as $t
            }
        }
    )*};
}
uniform_int!(u8 i32 usize i16);

pub trait Distribution<T> {
    fn sample(&self, rng: &mut dyn Rng) -> T;
    fn iter<R: Rng>(self, rng: R) -> Samples<T, Self, R>
    where
        Self: Sized,
    {
        Samples { dist: self, rng, _t: PhantomData }
    }
}

pub struct Samples<T, D, R> {
    dist: D,
    rng: R,
    _t: PhantomData<T>,
}
impl<T, D: Distribution<T>, R: Rng> Iterator for Samples<T, D, R> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        Some(self.dist.sample(&mut self.rng))
    }
}
impl<T, D: Distribution<T>, R: Rng> FusedIterator for Samples<T, D, R> {}

struct Normal { mean: f64, dev: f64 }
struct Exponential(f64);
struct Poisson { lambda: f64 }
struct Dice(u32, RangeInclusive<i32>);
struct Weighted<T>(Vec<(T, f64)>, f64);

fn unit(mut rng: &mut dyn Rng) -> f64 {
    f64::sample(&mut rng)
}

impl Distribution<f64> for Normal {
    fn sample(&self, rng: &mut dyn Rng) -> f64 {
        loop {
            let (u, v) = (2.0 * unit(rng) - 1.0, 2.0 * unit(rng) - 1.0);
            let s = u * u + v * v;
            if s > 0.0 && s < 1.0 {
                break self.mean + self.dev * u * (-2.0 * s.ln() / s).sqrt();
            }
        }
    }
}
impl Distribution<f64> for Exponential {
    fn sample(&self, rng: &mut dyn Rng) -> f64 {
        -(1.0 - unit(rng)).ln() / self.0
    }
}
impl Distribution<u32> for Poisson {
    fn sample(&self, rng: &mut dyn Rng) -> u32 {
        let limit = (-self.lambda).exp();
        let mut p = unit(rng);
        let mut k = 0;
        while p > limit {
            p *= unit(rng);
            k += 1;
        }
        k
    }
}
impl Distribution<i32> for Dice {
    fn sample(&self, mut rng: &mut dyn Rng) -> i32 {
        (0..self.0).map(|_| i32::between(&mut rng, self.1.clone())).sum()
    }
}
impl<T: Clone> Weighted<T> {
    fn new(items: impl IntoIterator<Item = (T, f64)>) -> Self {
        let mut acc = 0.0;
        let items = items.into_iter().map(|(t, w)| { acc += w; (t, acc) }).collect();
        Weighted(items, acc)
    }
}
impl<T: Clone> Distribution<T> for Weighted<T> {
    fn sample(&self, rng: &mut dyn Rng) -> T {
        let x = unit(rng) * self.1;
        let i = self.0.partition_point(|(_, acc)| *acc <= x);
        self.0[i].0.clone()
    }
}

/// Welford's running moments.
#[derive(Default, Clone, Copy, Debug)]
struct Moments { n: u64, mean: f64, m2: f64, m3: f64, min: Option<f64>, max: Option<f64> }

impl Moments {
    fn push(&mut self, x: f64) {
        let n1 = self.n as f64;
        self.n += 1;
        let n = self.n as f64;
        let d = x - self.mean;
        let dn = d / n;
        let t = d * dn * n1;
        self.m3 += t * dn * (n - 2.0) - 3.0 * dn * self.m2;
        self.m2 += t;
        self.mean += dn;
        self.min = Some(self.min.map_or(x, |m| m.min(x)));
        self.max = self.max.map(|m| m.max(x)).or(Some(x));
    }
    fn variance(&self) -> f64 { self.m2 / self.n.saturating_sub(1) as f64 }
    fn skew(&self) -> f64 { (self.n as f64).sqrt() * self.m3 / self.m2.powf(1.5) }
    fn merge(self, o: Moments) -> Moments {
        let n = (self.n + o.n) as f64;
        let d = o.mean - self.mean;
        let (a, b) = (self.n as f64, o.n as f64);
        Moments {
            n: self.n + o.n,
            mean: self.mean + d * b / n,
            m2: self.m2 + o.m2 + d * d * a * b / n,
            m3: self.m3 + o.m3 + d.powi(3) * a * b * (a - b) / (n * n) + 3.0 * d * (a * o.m2 - b * self.m2) / n,
            min: self.min.into_iter().chain(o.min).reduce(f64::min),
            max: self.max.into_iter().chain(o.max).reduce(f64::max),
        }
    }
}
impl Extend<f64> for Moments {
    fn extend<I: IntoIterator<Item = f64>>(&mut self, it: I) { for x in it { self.push(x) } }
}
impl FromIterator<f64> for Moments {
    fn from_iter<I: IntoIterator<Item = f64>>(it: I) -> Self { let mut m = Self::default(); m.extend(it); m }
}
impl Display for Moments {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let p = f.precision().unwrap_or(2);
        write!(f, "n={} mean={:.p$} dev={:.p$} skew={:+.p$} [{:.p$}, {:.p$}]", self.n, self.mean, self.variance().sqrt(), self.skew(), self.min.unwrap_or(f64::NAN), self.max.unwrap_or(f64::NAN))
    }
}

fn histogram(data: &[f64], range: Range<f64>, bins: usize) -> Vec<(f64, usize)> {
    let width = (range.end - range.start) / bins as f64;
    let mut out: Vec<(f64, usize)> = (0..bins).map(|i| (range.start + i as f64 * width, 0)).collect();
    for x in data.iter().filter(|x| range.contains(x)) {
        out[((x - range.start) / width) as usize].1 += 1;
    }
    out
}

fn chi_square(counts: &[u32]) -> f64 {
    let e = counts.iter().sum::<u32>() as f64 / counts.len() as f64;
    counts.iter().map(|&c| (c as f64 - e).powi(2) / e).sum()
}

fn main() {
    let mut sm = SplitMix(1234567);
    println!("{:?}", [sm.next_u64(), sm.next_u64(), sm.next_u64()]);
    let mut pcg = Pcg { state: 42, inc: 54 };
    println!("{:08x?}", (0..4).map(|_| pcg.next_u32()).collect::<Vec<_>>());
    let mut x = Xoshiro::seed(7);
    let mut y = x.clone();
    y.jump();
    println!("{:#018x} {:#018x} {}", x.next_u64(), y.next_u64(), x == y);

    println!("{:?}", x.random::<[u8; 6]>());
    println!("{:?}", x.random::<(i8, [bool; 4])>());
    println!("{:?}", (x.range(-5..5), x.range(10..=10usize), x.range::<u8>(..), x.range::<i16>((Bound::Excluded(32765), Bound::Unbounded))));
    println!("{:.17}", x.random::<f64>());
    let mut deck: Vec<u32> = (1..=12).collect();
    x.shuffle(&mut deck);
    println!("{deck:?} {:?} {:?}", x.choose(&deck), x.choose::<char>(&[]));

    let mut faces = [0u32; 6];
    (0..3000).for_each(|_| faces[x.range(0..6usize)] += 1);
    println!("{faces:?} chi2 {:.3}", chi_square(&faces));

    let normal: Vec<f64> = Normal { mean: 10.0, dev: 2.0 }.iter(&mut x).take(2000).collect();
    let m: Moments = normal.iter().copied().collect();
    println!("normal {m:.4}");
    let (a, b) = normal.split_at(700);
    let merged = a.iter().copied().collect::<Moments>().merge(b.iter().copied().collect());
    println!("merged agrees: {}", (merged.mean - m.mean).abs() < 1e-9 && (merged.variance() - m.variance()).abs() < 1e-9 && (merged.skew() - m.skew()).abs() < 1e-9);
    for (lo, n) in histogram(&normal, 4.0..16.0, 12) {
        println!("  {lo:>5.1} {n:>4} {}", "#".repeat(n / 12));
    }
    println!("exp {:.3}", Exponential(0.5).iter(&mut x).take(1000).collect::<Moments>());
    println!("poisson {}", Poisson { lambda: 3.5 }.iter(&mut x).take(1000).map(f64::from).collect::<Moments>());
    let mut sums = BTreeMap::new();
    for s in Dice(2, 1..=6).iter(Pcg { state: 1, inc: 1 }).take(720) {
        *sums.entry(s).or_insert(0u32) += 1;
    }
    println!("{sums:?}");
    let w = Weighted::new([("rare", 0.05), ("usual", 0.8), ("odd", 0.15)]);
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    w.iter(&mut y).take(1000).for_each(|s| *seen.entry(s).or_default() += 1);
    println!("{seen:?}");
    println!("empty: {}", Moments::default());
    let inside = (0..5000).filter(|_| { let (a, b): (f64, f64) = y.random(); a.hypot(b) <= 1.0 }).count();
    println!("pi ~ {}", 4.0 * inside as f64 / 5000.0);
    y.range(3..3);
}
