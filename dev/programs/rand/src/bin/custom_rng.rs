//! Implementing generators by hand, and generating varied data types with them.
use rand::distr::{Alphabetic, Alphanumeric, Distribution, SampleString, StandardUniform};
use rand::rand_core::{Infallible, SeedableRng, TryRng};
use rand::{Rng, RngExt};
use rand_chacha::ChaCha8Rng;
use std::fmt;

/// Classic xorshift64*.
#[derive(Debug, Clone)]
struct XorShift64Star(u64);
impl TryRng for XorShift64Star {
    type Error = Infallible;
    fn try_next_u32(&mut self) -> Result<u32, Infallible> {
        self.try_next_u64().map(|x| (x >> 32) as u32)
    }
    fn try_next_u64(&mut self) -> Result<u64, Infallible> {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        Ok(self.0.wrapping_mul(0x2545_F491_4F6C_DD1D))
    }
    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Infallible> {
        for chunk in dst.chunks_mut(8) {
            let bytes = self.next_u64().to_le_bytes();
            chunk.copy_from_slice(&bytes[..chunk.len()]);
        }
        Ok(())
    }
}
impl SeedableRng for XorShift64Star {
    type Seed = [u8; 8];
    fn from_seed(seed: [u8; 8]) -> Self {
        XorShift64Star(u64::from_le_bytes(seed).max(1))
    }
}

/// A source with a limited pool that reports an error when it dries up.
struct Pool<'a>(&'a [u8]);

#[derive(Debug, PartialEq)]
struct PoolEmpty { wanted: usize, left: usize }
impl fmt::Display for PoolEmpty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "entropy pool has {} bytes, {} requested", self.left, self.wanted)
    }
}
impl std::error::Error for PoolEmpty {}
impl TryRng for Pool<'_> {
    type Error = PoolEmpty;
    fn try_next_u32(&mut self) -> Result<u32, PoolEmpty> {
        let mut b = [0; 4];
        self.try_fill_bytes(&mut b).map(|_| u32::from_le_bytes(b))
    }
    fn try_next_u64(&mut self) -> Result<u64, PoolEmpty> {
        let mut b = [0; 8];
        self.try_fill_bytes(&mut b).map(|_| u64::from_le_bytes(b))
    }
    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), PoolEmpty> {
        let (head, tail) = self.0.split_at_checked(dst.len()).ok_or(PoolEmpty { wanted: dst.len(), left: self.0.len() })?;
        dst.copy_from_slice(head);
        self.0 = tail;
        Ok(())
    }
}

#[derive(Debug)]
struct Color { r: u8, g: u8, b: u8 }
impl Distribution<Color> for StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> Color {
        let [r, g, b] = rng.random();
        Color { r, g, b }
    }
}

fn token(rng: &mut dyn Rng, len: usize) -> String {
    (0..len).map(|_| rng.sample(Alphanumeric) as char).collect()
}

fn main() {
    let mut rng = XorShift64Star::seed_from_u64(1);
    println!("{:?}", rng);
    println!("{:?}", (0..4).map(|_| rng.next_u32()).collect::<Vec<_>>());
    println!("{} {} {}", rng.random::<u8>(), rng.random::<i16>(), rng.random::<u128>());
    println!("{:.6} {:.12} {}", rng.random::<f32>(), rng.random::<f64>(), rng.random::<bool>());
    println!("{:?} {:?}", rng.random::<char>(), rng.random::<(u8, i8, [u16; 3])>());
    println!("{:?}", (rng.random_range(-5..=5), rng.random_range('a'..='z'), rng.random_range(1.5..2.5f32)));
    println!("ratio: {}", (0..100).filter(|_| rng.random_ratio(1, 4)).count());
    let mut bytes = [0u8; 11];
    rng.fill(&mut bytes[..]);
    println!("{bytes:02x?}");
    let Color { r, g, b } = rng.random();
    println!("#{r:02x}{g:02x}{b:02x} then {:?}", rng.random::<Color>());

    let mut chacha = ChaCha8Rng::from_rng(&mut rng);
    println!("{} {}", token(&mut rng, 16), token(&mut chacha, 16));
    println!("{} {}", Alphabetic.sample_string(&mut chacha, 10), Alphanumeric.sample_string(&mut chacha, 10));
    let evens: Vec<u8> = chacha.random_iter::<u8>().filter(|n| n % 2 == 0).take(6).collect();
    println!("{evens:?}");

    let mut pool = Pool(b"0123456789abcdef!");
    println!("{:x?} {:x?}", pool.try_next_u32(), pool.try_next_u64());
    println!("{:?}", pool.try_next_u64());
    match ChaCha8Rng::try_from_rng(&mut pool) {
        Ok(_) => println!("seeded"),
        Err(e) => println!("cannot seed: {e}"),
    }
    let (lo, hi) = (rng.random_range(10..20), rng.random_range(0..5));
    println!("about to sample the range {lo}..{hi}");
    println!("{}", rng.random_range(lo..hi));
}
