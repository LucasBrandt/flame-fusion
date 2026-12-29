//! Reed-Solomon coding over GF(256), with interleaving and burst errors.

use std::fmt;
use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Sub};

#[derive(Clone, Copy, PartialEq, Eq, Default, Hash)]
#[repr(transparent)]
struct Gf(u8);

struct Tables {
    exp: [u8; 510],
    log: [u8; 256],
}

static TABLES: Tables = Tables::build(0x11d);

impl Tables {
    const fn build(poly: u16) -> Tables {
        let mut t = Tables { exp: [0; 510], log: [0; 256] };
        let mut x = 1u16;
        let mut i = 0usize;
        while i < 255 {
            t.exp[i] = x as u8;
            t.exp[i + 255] = x as u8;
            t.log[x as usize] = i as u8;
            x <<= 1;
            if x > 0xff {
                x ^= poly;
            }
            i += 1;
        }
        t
    }
}

impl Gf {
    const ZERO: Gf = Gf(0);
    const ONE: Gf = Gf(1);
    fn alpha(n: usize) -> Gf {
        Gf(TABLES.exp[n % 255])
    }
    fn pow(self, n: usize) -> Gf {
        match self {
            Gf(0) if n == 0 => Gf::ONE,
            Gf(0) => Gf::ZERO,
            Gf(x) => Gf::alpha(TABLES.log[x as usize] as usize * n),
        }
    }
    fn inv(self) -> Gf {
        assert_ne!(self, Gf::ZERO, "zero has no inverse");
        Gf(TABLES.exp[255 - TABLES.log[self.0 as usize] as usize])
    }
}

impl fmt::Debug for Gf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02x}", self.0)
    }
}
impl Add for Gf {
    type Output = Gf;
    #[allow(clippy::suspicious_arithmetic_impl)]
    fn add(self, o: Gf) -> Gf {
        Gf(self.0 ^ o.0)
    }
}
impl Sub for Gf {
    type Output = Gf;
    fn sub(self, o: Gf) -> Gf {
        self + o
    }
}
impl AddAssign for Gf {
    fn add_assign(&mut self, o: Gf) {
        self.0 ^= o.0;
    }
}
impl Mul for Gf {
    type Output = Gf;
    fn mul(self, o: Gf) -> Gf {
        if self.0 == 0 || o.0 == 0 {
            return Gf(0);
        }
        Gf(TABLES.exp[TABLES.log[self.0 as usize] as usize + TABLES.log[o.0 as usize] as usize])
    }
}
impl MulAssign for Gf {
    fn mul_assign(&mut self, o: Gf) {
        *self = *self * o
    }
}
impl Div for Gf {
    type Output = Gf;
    fn div(self, o: Gf) -> Gf {
        self * o.inv()
    }
}
impl std::iter::Sum for Gf {
    fn sum<I: Iterator<Item = Gf>>(i: I) -> Gf {
        i.fold(Gf::ZERO, Add::add)
    }
}

/// Coefficients from low to high degree.
#[derive(Clone, PartialEq, Debug, Default)]
struct Poly(Vec<Gf>);

impl Poly {
    fn trim(mut self) -> Self {
        let keep = self.0.iter().rposition(|c| *c != Gf::ZERO).map_or(0, |i| i + 1);
        self.0.truncate(keep);
        self
    }
    fn degree(&self) -> usize {
        self.0.len().saturating_sub(1)
    }
    fn eval(&self, x: Gf) -> Gf {
        self.0.iter().rev().fold(Gf::ZERO, |acc, &c| acc * x + c)
    }
    fn scale(&self, k: Gf) -> Poly {
        self.0.iter().map(|&c| c * k).collect()
    }
    fn shift(&self, n: usize) -> Poly {
        std::iter::repeat_n(Gf::ZERO, n).chain(self.0.iter().copied()).collect()
    }
    /// Formal derivative: even terms vanish in characteristic two.
    fn derivative(&self) -> Poly {
        self.0.iter().enumerate().skip(1).map(|(i, &c)| if i % 2 == 1 { c } else { Gf::ZERO }).collect::<Poly>().trim()
    }
}
impl FromIterator<Gf> for Poly {
    fn from_iter<T: IntoIterator<Item = Gf>>(iter: T) -> Self {
        Poly(iter.into_iter().collect())
    }
}
impl Add for &Poly {
    type Output = Poly;
    fn add(self, o: &Poly) -> Poly {
        let n = self.0.len().max(o.0.len());
        (0..n).map(|i| *self.0.get(i).unwrap_or(&Gf::ZERO) + *o.0.get(i).unwrap_or(&Gf::ZERO)).collect::<Poly>().trim()
    }
}
impl Mul for &Poly {
    type Output = Poly;
    fn mul(self, o: &Poly) -> Poly {
        if self.0.is_empty() || o.0.is_empty() {
            return Poly::default();
        }
        let mut out = vec![Gf::ZERO; self.0.len() + o.0.len() - 1];
        for (i, &a) in self.0.iter().enumerate() {
            for (j, &b) in o.0.iter().enumerate() {
                out[i + j] += a * b;
            }
        }
        Poly(out)
    }
}

#[derive(Debug, PartialEq)]
enum Uncorrectable {
    TooManyErrors,
    BadErasures(usize),
    Residue,
}

struct Codec<const PARITY: usize> {
    generator: [Gf; PARITY],
}

impl<const PARITY: usize> Codec<PARITY> {
    const LIMIT: usize = 255 - PARITY;

    fn new() -> Self {
        const { assert!(PARITY > 0 && PARITY < 255) };
        let g = (0..PARITY).map(Gf::alpha).fold(Poly(vec![Gf::ONE]), |p, r| &p * &Poly(vec![r, Gf::ONE]));
        let mut generator = [Gf::ZERO; PARITY];
        generator.copy_from_slice(&g.0[..PARITY]);
        Codec { generator }
    }

    fn encode(&self, data: &[u8]) -> Vec<u8> {
        assert!(data.len() <= Self::LIMIT, "{} bytes do not fit, the limit is {}", data.len(), Self::LIMIT);
        let mut reg = [Gf::ZERO; PARITY];
        for &b in data {
            let feedback = Gf(b) + reg[PARITY - 1];
            reg.copy_within(..PARITY - 1, 1);
            reg[0] = Gf::ZERO;
            for (r, &g) in reg.iter_mut().zip(&self.generator) {
                *r += feedback * g;
            }
        }
        data.iter().copied().chain(reg.iter().rev().map(|g| g.0)).collect()
    }

    fn syndromes(&self, code: &[u8]) -> Poly {
        (0..PARITY).map(|i| code.iter().fold(Gf::ZERO, |acc, &b| acc * Gf::alpha(i) + Gf(b))).collect::<Poly>()
    }

    /// Corrects in place; returns how many bytes were changed.
    fn decode(&self, code: &mut [u8], erasures: &[usize]) -> Result<usize, Uncorrectable> {
        let s = self.syndromes(code);
        if s.0.iter().all(|&x| x == Gf::ZERO) {
            return Ok(0);
        }
        let n = code.len();
        if let Some(&bad) = erasures.iter().find(|&&e| e >= n) {
            return Err(Uncorrectable::BadErasures(bad));
        }
        if erasures.len() > PARITY {
            return Err(Uncorrectable::TooManyErrors);
        }
        let erased = erasures.iter().fold(Poly(vec![Gf::ONE]), |p, &e| &p * &Poly(vec![Gf::ONE, Gf::alpha(n - 1 - e)]));

        // Berlekamp-Massey, started from the erasure locator
        let (mut c, mut b) = (erased.clone(), erased.clone());
        let mut l = erasures.len();
        let mut m = 1;
        let mut last = Gf::ONE;
        for k in erasures.len()..PARITY {
            let d: Gf = (0..=l.min(k)).map(|i| c.0.get(i).copied().unwrap_or_default() * s.0[k - i]).sum();
            if d == Gf::ZERO {
                m += 1;
                continue;
            }
            let next = &c + &b.scale(d / last).shift(m);
            if 2 * l <= k + erasures.len() {
                l = k + erasures.len() + 1 - l;
                b = std::mem::replace(&mut c, next);
                last = d;
                m = 1;
            } else {
                c = next;
                m += 1;
            }
        }
        let errors = c.degree();
        if 2 * errors > PARITY + erasures.len() {
            return Err(Uncorrectable::TooManyErrors);
        }
        let positions: Vec<usize> = (0..n).filter(|&i| c.eval(Gf::alpha(n - 1 - i).inv()) == Gf::ZERO).collect();
        if positions.len() != errors {
            return Err(Uncorrectable::TooManyErrors);
        }
        let mut omega = &s * &c;
        omega.0.truncate(PARITY);
        let slope = c.derivative();
        let mut fixed = 0;
        for i in positions {
            let x = Gf::alpha(n - 1 - i);
            let value = omega.eval(x.inv()) * x / slope.eval(x.inv());
            code[i] ^= value.0;
            fixed += usize::from(value != Gf::ZERO);
        }
        if self.syndromes(code).trim().0.is_empty() { Ok(fixed) } else { Err(Uncorrectable::Residue) }
    }
}

fn interleave(blocks: &[Vec<u8>]) -> Vec<u8> {
    let longest = blocks.iter().map(Vec::len).max().unwrap_or(0);
    (0..longest).flat_map(|i| blocks.iter().filter_map(move |b| b.get(i).copied())).collect()
}

fn deinterleave(stream: &[u8], lens: &[usize]) -> Vec<Vec<u8>> {
    let mut out: Vec<Vec<u8>> = lens.iter().map(|&l| Vec::with_capacity(l)).collect();
    let mut it = stream.iter();
    while out.iter().zip(lens).any(|(b, &l)| b.len() < l) {
        for (b, &l) in out.iter_mut().zip(lens) {
            if b.len() < l {
                b.extend(it.next());
            }
        }
    }
    out
}

fn main() {
    println!("{:?}", (0..10).map(|i| Gf::alpha(i * 7)).collect::<Vec<_>>());
    let ok = (1..=255u8).all(|x| Gf(x) * Gf(x).inv() == Gf::ONE && Gf(x).pow(255) == Gf::ONE);
    println!("field ok: {ok}, 0^0={:?} 53*ca={:?}", Gf(0).pow(0), Gf(0x53) * Gf(0xca));
    let codec = Codec::<8>::new();
    println!("generator {:?}", codec.generator);

    let msg = b"hello, reed-solomon";
    let sent = codec.encode(msg);
    println!("{}", sent[msg.len()..].escape_ascii());
    let mut rng = 12345u32;
    let mut rand = |n: usize| {
        rng = rng.wrapping_mul(1103515245).wrapping_add(12345);
        (rng >> 16) as usize % n
    };
    for errors in 0..=6 {
        let mut got = sent.clone();
        let mut at = vec![];
        while at.len() < errors {
            let p = rand(got.len());
            if !at.contains(&p) {
                at.push(p);
                got[p] ^= 1 + rand(255) as u8;
            }
        }
        let r = codec.decode(&mut got, &[]);
        println!("{errors} errors: {r:?} restored {}", got == sent);
        if errors > 4 {
            let mut got = sent.clone();
            at.iter().for_each(|&p| got[p] = 0);
            println!("  as erasures: {:?} restored {}", codec.decode(&mut got, &at), got == sent);
        }
    }
    let mut mixed = sent.clone();
    for (p, v) in [(0, 0), (1, 0), (2, 0), (3, 0), (10, 0xff), (20, 0xff)] {
        mixed[p] = v;
    }
    println!("4 erasures and 2 errors: {:?} {:?}", codec.decode(&mut mixed, &[0, 1, 2, 3]), String::from_utf8_lossy(&mixed[..19]));
    println!("{:?}", codec.decode(&mut vec![1; 12], &[40]));
    println!("{:?}", codec.decode(&mut vec![1; 12], &[0, 1, 2, 3, 4, 5, 6, 7, 8]));

    let text = "A burst of noise wipes out neighbouring bytes, but interleaving spreads them over many blocks.";
    let codec = Codec::<6>::new();
    let blocks: Vec<Vec<u8>> = text.as_bytes().chunks(20).map(|c| codec.encode(c)).collect();
    let lens: Vec<usize> = blocks.iter().map(|b| b.len()).collect();
    let mut wire = interleave(&blocks);
    wire[30..45].fill(b'?');
    let mut plain = String::new();
    for (i, mut b) in deinterleave(&wire, &lens).into_iter().enumerate() {
        let r = codec.decode(&mut b, &[]);
        b.truncate(b.len() - 6);
        println!("block {i}: {r:?} {:?}", String::from_utf8_lossy(&b));
        plain.push_str(&String::from_utf8(b).unwrap_or_default());
    }
    println!("{}", plain == text);
    let full: Vec<u8> = (0..=246).collect();
    let mut long = Codec::<8>::new().encode(&full);
    long[100] ^= 0x80;
    println!("{:?} {}", Codec::<8>::new().decode(&mut long, &[]), long[100]);
    codec.encode(&vec![0; 250]);
}
