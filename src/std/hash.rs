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
