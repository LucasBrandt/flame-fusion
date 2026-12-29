//! SHA-256, SHA-1, HMAC, PBKDF2, base64 and hex behind one Digest trait.

use std::fmt::{self, LowerHex, Write as _};
use std::io::{self, Read, Write};

pub trait Digest: Default + Clone {
    const NAME: &'static str;
    const BLOCK: usize;
    type Output: AsRef<[u8]> + Copy + PartialEq + fmt::Debug;

    fn update(&mut self, data: &[u8]);
    fn finalize(self) -> Self::Output;

    fn digest(data: impl AsRef<[u8]>) -> Self::Output {
        let mut d = Self::default();
        d.update(data.as_ref());
        d.finalize()
    }
}

const PRIMES: [u32; 64] = {
    let mut out = [0; 64];
    let (mut n, mut found) = (2, 0);
    while found < 64 {
        let mut d = 2;
        while d * d <= n && n % d != 0 {
            d += 1;
        }
        if d * d > n {
            out[found] = n;
            found += 1;
        }
        n += 1;
    }
    out
};

/// First 32 bits of the fractional part of the cube (or square) root, by bisection on integers.
const fn root_bits(p: u32, cube: bool) -> u32 {
    let (mut lo, mut hi) = (0u128, 1u128 << 37);
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        let (value, target) = if cube { (mid * mid * mid, (p as u128) << 96) } else { (mid * mid, (p as u128) << 64) };
        if value <= target {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo as u32
}

static K: [u32; 64] = {
    let mut k = [0; 64];
    let mut i = 0;
    while i < 64 {
        k[i] = root_bits(PRIMES[i], true);
        i += 1;
    }
    k
};

#[derive(Clone)]
struct Blocks<const N: usize> {
    buf: [u8; N],
    used: usize,
    total: u64,
}

impl<const N: usize> Default for Blocks<N> {
    fn default() -> Self {
        Blocks { buf: [0; N], used: 0, total: 0 }
    }
}

impl<const N: usize> Blocks<N> {
    fn feed(&mut self, mut data: &[u8], mut f: impl FnMut(&[u8; N])) {
        self.total = self.total.wrapping_add(data.len() as u64);
        if self.used > 0 {
            let n = data.len().min(N - self.used);
            let (now, later) = data.split_at(n);
            self.buf[self.used..][..n].copy_from_slice(now);
            self.used += n;
            data = later;
            if self.used < N {
                return;
            }
            f(&self.buf);
            self.used = 0;
        }
        let mut chunks = data.chunks_exact(N);
        for c in chunks.by_ref() {
            f(c.try_into().unwrap());
        }
        let rest = chunks.remainder();
        self.buf[..rest.len()].copy_from_slice(rest);
        self.used = rest.len();
    }

    fn pad(mut self, mut f: impl FnMut(&[u8; N])) {
        let bits = self.total << 3;
        self.buf[self.used] = 0x80;
        self.buf[self.used + 1..].fill(0);
        if self.used + 9 > N {
            f(&self.buf);
            self.buf = [0; N];
        }
        self.buf[N - 8..].copy_from_slice(&bits.to_be_bytes());
        f(&self.buf);
    }
}

#[derive(Clone)]
pub struct Sha256 {
    h: [u32; 8],
    blocks: Blocks<64>,
}

impl Default for Sha256 {
    fn default() -> Self {
        Sha256 { h: std::array::from_fn(|i| root_bits(PRIMES[i], false)), blocks: Blocks::default() }
    }
}

fn sha256_block(h: &mut [u32; 8], block: &[u8; 64]) {
    let mut w = [0u32; 64];
    for (w, b) in w.iter_mut().zip(block.chunks_exact(4)) {
        *w = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
    }
    for i in 16..64 {
        let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
        let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = *h;
    for (&k, &w) in K.iter().zip(&w) {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let ch = (e & f) ^ (!e & g);
        let t1 = [s1, ch, k, w].into_iter().fold(hh, u32::wrapping_add);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        (hh, g, f, e, d, c, b, a) = (g, f, e, d.wrapping_add(t1), c, b, a, t1.wrapping_add(s0.wrapping_add(maj)));
    }
    for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
        *x = x.wrapping_add(y);
    }
}

impl Digest for Sha256 {
    const NAME: &'static str = "sha256";
    const BLOCK: usize = 64;
    type Output = [u8; 32];

    fn update(&mut self, data: &[u8]) {
        let Self { h, blocks } = self;
        blocks.feed(data, |b| sha256_block(h, b));
    }
    fn finalize(mut self) -> [u8; 32] {
        self.blocks.pad(|b| sha256_block(&mut self.h, b));
        let mut out = [0; 32];
        for (o, x) in out.chunks_exact_mut(4).zip(self.h) {
            o.copy_from_slice(&x.to_be_bytes());
        }
        out
    }
}

#[derive(Clone)]
pub struct Sha1([u32; 5], Blocks<64>);

impl Default for Sha1 {
    fn default() -> Self {
        Sha1([0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0], Blocks::default())
    }
}

fn sha1_block(h: &mut [u32; 5], block: &[u8; 64]) {
    let mut w: Vec<u32> = block.chunks(4).map(|b| b.iter().fold(0, |a, &x| a << 8 | x as u32)).collect();
    while w.len() < 80 {
        let n = w.len();
        w.push((w[n - 3] ^ w[n - 8] ^ w[n - 14] ^ w[n - 16]).rotate_left(1));
    }
    let mut s = *h;
    for (i, w) in w.iter().enumerate() {
        let [a, b, c, d, e] = s;
        let (f, k) = match i / 20 {
            0 => (b & c | !b & d, 0x5a827999),
            1 => (b ^ c ^ d, 0x6ed9eba1),
            2 => (b & c | b & d | c & d, 0x8f1bbcdc),
            _ => (b ^ c ^ d, 0xca62c1d6u32),
        };
        let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*w);
        s = [t, a, b.rotate_left(30), c, d];
    }
    h.iter_mut().zip(s).for_each(|(x, y)| *x = x.wrapping_add(y));
}

impl Digest for Sha1 {
    const NAME: &'static str = "sha1";
    const BLOCK: usize = 64;
    type Output = [u8; 20];
    fn update(&mut self, data: &[u8]) {
        let Sha1(h, b) = self;
        b.feed(data, |x| sha1_block(h, x));
    }
    fn finalize(self) -> [u8; 20] {
        let Sha1(mut h, b) = self;
        b.pad(|x| sha1_block(&mut h, x));
        let mut out = [0u8; 20];
        h.iter().flat_map(|x| x.to_be_bytes()).zip(out.iter_mut()).for_each(|(b, o)| *o = b);
        out
    }
}

#[derive(Clone)]
struct Hmac<D: Digest> {
    inner: D,
    outer: D,
}

impl<D: Digest> Hmac<D> {
    fn new(key: &[u8]) -> Self {
        let mut k = if key.len() > D::BLOCK { D::digest(key).as_ref().to_vec() } else { key.to_vec() };
        k.resize(D::BLOCK, 0);
        let mut mac = Hmac { inner: D::default(), outer: D::default() };
        mac.inner.update(&k.iter().map(|b| b ^ 0x36).collect::<Vec<_>>());
        mac.outer.update(&k.iter().map(|b| b ^ 0x5c).collect::<Vec<_>>());
        mac
    }
    fn mac(mut self, parts: &[&[u8]]) -> D::Output {
        parts.iter().for_each(|p| self.inner.update(p));
        self.outer.update(self.inner.finalize().as_ref());
        self.outer.finalize()
    }
}

fn pbkdf2<D: Digest>(password: &str, salt: &[u8], rounds: u32, len: usize) -> Vec<u8> {
    let prf = Hmac::<D>::new(password.as_bytes());
    (1u32..)
        .flat_map(|i| {
            let mut u = prf.clone().mac(&[salt, &i.to_be_bytes()]);
            let mut t = u.as_ref().to_vec();
            for _ in 1..rounds {
                u = prf.clone().mac(&[u.as_ref()]);
                t.iter_mut().zip(u.as_ref()).for_each(|(a, b)| *a ^= b);
            }
            t
        })
        .take(len)
        .collect()
}

struct Hex<T>(T);
impl<T: AsRef<[u8]>> LowerHex for Hex<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let max = f.precision().unwrap_or(usize::MAX);
        for b in self.0.as_ref().iter().take(max) {
            write!(f, "{b:02x}")?;
        }
        if max < self.0.as_ref().len() { f.write_char('…') } else { Ok(()) }
    }
}

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(data: &[u8]) -> String {
    let mut s = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (0..3).fold(0u32, |a, i| a << 8 | *c.get(i).unwrap_or(&0) as u32);
        for i in 0..4 {
            s.push(if i <= c.len() { ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    s
}

fn unbase64(s: &str) -> Result<Vec<u8>, String> {
    let body = s.trim_end_matches('=');
    if s.len() % 4 != 0 || s.len() - body.len() > 2 {
        return Err(format!("bad length {} with {} padding", s.len(), s.len() - body.len()));
    }
    let mut out = vec![];
    let (mut acc, mut bits) = (0u32, 0);
    for (i, b) in body.bytes().enumerate() {
        let v = ALPHABET.iter().position(|&a| a == b).ok_or_else(|| format!("bad byte {:?} at {i}", b as char))?;
        acc = acc << 6 | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    if acc != 0 { Err("trailing bits".to_string()) } else { Ok(out) }
}

struct HashingReader<R, D>(R, D);
impl<R: Read, D: Digest> Read for HashingReader<R, D> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.0.read(buf)?;
        self.1.update(&buf[..n]);
        Ok(n)
    }
}

fn show<D: Digest>(inputs: &[&str]) {
    for i in inputs {
        println!("{:<7}{:<12.10}{:x}", D::NAME, format!("{i:?}"), Hex(D::digest(i)));
    }
}

fn main() -> io::Result<()> {
    println!("{:08x?}", &K[..4]);
    let fifty_six = "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
    show::<Sha256>(&["", "abc", fifty_six, &"a".repeat(1000)]);
    show::<Sha1>(&["", "abc", fifty_six]);

    let text = "The quick brown fox jumps over the lazy dog".repeat(5);
    let whole = Sha256::digest(&text);
    for step in [1, 7, 63, 64, 65, 200] {
        let mut d = Sha256::default();
        text.as_bytes().chunks(step).for_each(|c| d.update(c));
        assert_eq!(d.finalize(), whole, "step {step}");
    }
    println!("pieces agree: {:.6x}", Hex(whole));

    let mac = Hmac::<Sha256>::new(b"key").mac(&[b"The quick brown fox ", b"jumps over the lazy dog"]);
    println!("hmac {:x}", Hex(mac));
    println!("long key {:x}", Hex(Hmac::<Sha1>::new(&[0xaa; 80]).mac(&[b"Test Using Larger Than Block-Size Key - Hash Key First"])));
    println!("pbkdf2 {:x}", Hex(pbkdf2::<Sha1>("password", b"salt", 2, 20)));
    println!("pbkdf2 {:x}", Hex(pbkdf2::<Sha256>("passwd", b"salt", 1, 64)));

    for s in ["", "f", "fo", "foo", "foob", "fooba", "foobar", "\u{1f980}"] {
        let e = base64(s.as_bytes());
        println!("{s:?} -> {e:?} -> {:?}", unbase64(&e).map(|b| String::from_utf8(b).unwrap()));
    }
    println!("{:?}", ["Zg=", "Z===", "Zm9%", "Zh=="].map(unbase64));

    let mut r = HashingReader(io::Cursor::new(b"streamed ".repeat(100)).take(850), Sha1::default());
    let mut sink = Vec::new();
    let n = io::copy(&mut r, &mut sink)?;
    println!("{n} bytes, {:x}, same {}", Hex(r.1.finalize()), Sha1::digest(&sink) == Sha1::digest(&b"streamed ".repeat(100)[..850]));
    let mut out = io::stdout().lock();
    out.write_all(base64(&sink[..30]).as_bytes())?;
    writeln!(out)?;

    // small proof of work
    let nonce = (0u32..).find(|n| Sha256::digest(format!("block {n}"))[0] == 0).unwrap();
    writeln!(out, "nonce {nonce}: {:.4x}", Hex(Sha256::digest(format!("block {nonce}"))))
}
