use std::marker::PhantomData;

pub trait Hasher {
    fn finish(&self) -> u64;
    fn write(&mut self, bytes: &[u8]);
    fn write_u8(&mut self, i: u8) { self.write(&[i]) }
    fn write_u16(&mut self, i: u16) { self.write(&i.to_ne_bytes()) }
    fn write_u32(&mut self, i: u32) { self.write(&i.to_ne_bytes()) }
    fn write_u64(&mut self, i: u64) { self.write(&i.to_ne_bytes()) }
    fn write_u128(&mut self, i: u128) { self.write(&i.to_ne_bytes()) }
    fn write_usize(&mut self, i: usize) { self.write(&i.to_ne_bytes()) }
    fn write_i8(&mut self, i: i8) { self.write_u8(i as u8) }
    fn write_i16(&mut self, i: i16) { self.write_u16(i as u16) }
    fn write_i32(&mut self, i: i32) { self.write_u32(i as u32) }
    fn write_i64(&mut self, i: i64) { self.write_u64(i as u64) }
    fn write_i128(&mut self, i: i128) { self.write_u128(i as u128) }
    fn write_isize(&mut self, i: isize) { self.write_usize(i as usize) }
    fn write_length_prefix(&mut self, len: usize) { self.write_usize(len) }
    fn write_str(&mut self, s: &str) {
        self.write(s.as_bytes());
        self.write_u8(0xff);
    }
}

impl<H: Hasher + ?Sized> Hasher for &mut H {
    fn finish(&self) -> u64 { (**self).finish() }
    fn write(&mut self, bytes: &[u8]) { (**self).write(bytes) }
    fn write_u8(&mut self, i: u8) { (**self).write_u8(i) }
    fn write_u16(&mut self, i: u16) { (**self).write_u16(i) }
    fn write_u32(&mut self, i: u32) { (**self).write_u32(i) }
    fn write_u64(&mut self, i: u64) { (**self).write_u64(i) }
    fn write_u128(&mut self, i: u128) { (**self).write_u128(i) }
    fn write_usize(&mut self, i: usize) { (**self).write_usize(i) }
    fn write_i8(&mut self, i: i8) { (**self).write_i8(i) }
    fn write_i16(&mut self, i: i16) { (**self).write_i16(i) }
    fn write_i32(&mut self, i: i32) { (**self).write_i32(i) }
    fn write_i64(&mut self, i: i64) { (**self).write_i64(i) }
    fn write_i128(&mut self, i: i128) { (**self).write_i128(i) }
    fn write_isize(&mut self, i: isize) { (**self).write_isize(i) }
    fn write_length_prefix(&mut self, len: usize) { (**self).write_length_prefix(len) }
    fn write_str(&mut self, s: &str) { (**self).write_str(s) }
}

impl Hasher for DefaultHasher {
    #[rb("$0.finish")] fn finish(&self) -> u64;
    #[rb("$0.write($1)")] fn write(&mut self, bytes: &[u8]);
    #[rb("$0.write_int($1, :u8)")] fn write_u8(&mut self, i: u8);
    #[rb("$0.write_int($1, :u16)")] fn write_u16(&mut self, i: u16);
    #[rb("$0.write_int($1, :u32)")] fn write_u32(&mut self, i: u32);
    #[rb("$0.write_int($1, :u64)")] fn write_u64(&mut self, i: u64);
    #[rb("$0.write_int($1, :u128)")] fn write_u128(&mut self, i: u128);
    #[rb("$0.write_int($1, :usize)")] fn write_usize(&mut self, i: usize);
    #[rb("$0.write_int($1, :i8)")] fn write_i8(&mut self, i: i8);
    #[rb("$0.write_int($1, :i16)")] fn write_i16(&mut self, i: i16);
    #[rb("$0.write_int($1, :i32)")] fn write_i32(&mut self, i: i32);
    #[rb("$0.write_int($1, :i64)")] fn write_i64(&mut self, i: i64);
    #[rb("$0.write_int($1, :i128)")] fn write_i128(&mut self, i: i128);
    #[rb("$0.write_int($1, :isize)")] fn write_isize(&mut self, i: isize);
}

// SipHash-2-4. What std's own maps take is 1-3, which is DefaultHasher.
#[derive(Clone)]
pub struct SipHasher {
    k0: u64,
    k1: u64,
    seen: Vec<u8>,
}

impl SipHasher {
    pub fn new() -> SipHasher {
        SipHasher::new_with_keys(0, 0)
    }

    pub fn new_with_keys(key0: u64, key1: u64) -> SipHasher {
        SipHasher { k0: key0, k1: key1, seen: Vec::new() }
    }

    // After all whole words, and what is left over.
    fn state(&self) -> ([u64; 4], u64) {
        let mut v = [self.k0 ^ 0x736f6d6570736575, self.k1 ^ 0x646f72616e646f6d, self.k0 ^ 0x6c7967656e657261, self.k1 ^ 0x7465646279746573];
        let mut words = self.seen.chunks_exact(8);
        for w in words.by_ref() {
            sip_word(&mut v, w.iter().rev().fold(0, |m, b| m << 8 | *b as u64));
        }
        (v, words.remainder().iter().rev().fold(0, |m, b| m << 8 | *b as u64))
    }
}

pub struct Sip24Rounds;

impl std::fmt::Debug for SipHasher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        #[derive(Debug)]
        struct State { v0: u64, v2: u64, v1: u64, v3: u64 }
        #[derive(Debug)]
        struct Hasher { k0: u64, k1: u64, length: usize, state: State, tail: u64, ntail: usize, _marker: PhantomData<Sip24Rounds> }
        #[derive(Debug)]
        struct SipHasher24 { hasher: Hasher }
        let ([v0, v1, v2, v3], tail) = self.state();
        let length = self.seen.len();
        let hasher = Hasher { k0: self.k0, k1: self.k1, length, state: State { v0, v2, v1, v3 }, tail, ntail: length % 8, _marker: PhantomData };
        f.debug_tuple("SipHasher").field(&SipHasher24 { hasher }).finish()
    }
}

impl Default for SipHasher {
    fn default() -> SipHasher {
        SipHasher::new()
    }
}

impl Hasher for SipHasher {
    fn write(&mut self, bytes: &[u8]) {
        self.seen.extend_from_slice(bytes);
    }

    fn finish(&self) -> u64 {
        let (mut v, rest) = self.state();
        sip_word(&mut v, (self.seen.len() as u64) << 56 | rest);
        v[2] ^= 0xff;
        for _ in 0..4 {
            sip_round(&mut v);
        }
        v[0] ^ v[1] ^ v[2] ^ v[3]
    }
}

fn sip_word(v: &mut [u64; 4], m: u64) {
    v[3] ^= m;
    sip_round(v);
    sip_round(v);
    v[0] ^= m;
}

fn sip_round(v: &mut [u64; 4]) {
    v[0] = v[0].wrapping_add(v[1]);
    v[2] = v[2].wrapping_add(v[3]);
    v[1] = v[1].rotate_left(13) ^ v[0];
    v[3] = v[3].rotate_left(16) ^ v[2];
    v[0] = v[0].rotate_left(32);
    v[2] = v[2].wrapping_add(v[1]);
    v[0] = v[0].wrapping_add(v[3]);
    v[1] = v[1].rotate_left(17) ^ v[2];
    v[3] = v[3].rotate_left(21) ^ v[0];
    v[2] = v[2].rotate_left(32);
}

pub trait BuildHasher {
    type Hasher: Hasher;
    fn build_hasher(&self) -> Self::Hasher;
    fn hash_one<T: Hash>(&self, x: T) -> u64 {
        let mut hasher = self.build_hasher();
        x.hash(&mut hasher);
        hasher.finish()
    }
}

// Different in every run, and one more for every new one, as in std: some programs take these
// for their random numbers.
#[derive(Clone)]
pub struct RandomState {
    k0: u64,
    k1: u64,
}

impl RandomState {
    pub fn new() -> RandomState {
        let (k0, k1) = next_keys();
        RandomState { k0, k1 }
    }
}

#[rb("Rust.hash_keys")]
fn next_keys() -> (u64, u64);

impl Default for RandomState {
    fn default() -> RandomState {
        RandomState::new()
    }
}

impl BuildHasher for RandomState {
    type Hasher = DefaultHasher;
    fn build_hasher(&self) -> DefaultHasher {
        keyed(self.k0, self.k1)
    }
}

#[rb("Rust::DefaultHasher.new($1, $2)")]
fn keyed(k0: u64, k1: u64) -> DefaultHasher;

impl std::fmt::Debug for RandomState {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("RandomState { .. }")
    }
}

pub struct BuildHasherDefault<H> {
    of: PhantomData<H>,
}

impl<H> BuildHasherDefault<H> {
    pub const fn new() -> Self {
        BuildHasherDefault { of: PhantomData }
    }
}

impl<H: Default + Hasher> BuildHasher for BuildHasherDefault<H> {
    type Hasher = H;
    fn build_hasher(&self) -> H {
        H::default()
    }
}

impl<H> Clone for BuildHasherDefault<H> {
    fn clone(&self) -> Self {
        BuildHasherDefault { of: PhantomData }
    }
}

impl<H> Default for BuildHasherDefault<H> {
    fn default() -> Self {
        BuildHasherDefault { of: PhantomData }
    }
}

impl<H> PartialEq for BuildHasherDefault<H> {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl<H> std::fmt::Debug for BuildHasherDefault<H> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("BuildHasherDefault")
    }
}
