// What random number generators and hashes do: wrapping, rotating and mixing 32 and 64 bits.
struct Xoshiro {
    s: [u64; 4],
}

impl Xoshiro {
    fn new(mut seed: u64) -> Self {
        let mut s = [0; 4];
        for x in s.iter_mut() {
            seed = seed.wrapping_add(0x9e3779b97f4a7c15);
            let mut z = seed;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
            *x = z ^ (z >> 31);
        }
        Xoshiro { s }
    }

    fn next(&mut self) -> u64 {
        let result = self.s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = self.s[1] << 17;
        self.s[2] ^= self.s[0];
        self.s[3] ^= self.s[1];
        self.s[1] ^= self.s[2];
        self.s[0] ^= self.s[3];
        self.s[2] ^= t;
        self.s[3] = self.s[3].rotate_left(45);
        result
    }

    fn below(&mut self, n: u32) -> u32 {
        ((self.next() >> 32) * n as u64 >> 32) as u32
    }

    fn fill(&mut self, out: &mut [u8]) {
        for chunk in out.chunks_mut(8) {
            let bytes = self.next().to_le_bytes();
            chunk.copy_from_slice(&bytes[..chunk.len()]);
        }
    }
}

fn mix(state: &mut [u32; 16]) {
    fn quarter(s: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
        s[a] = s[a].wrapping_add(s[b]);
        s[d] = (s[d] ^ s[a]).rotate_left(16);
        s[c] = s[c].wrapping_add(s[d]);
        s[b] = (s[b] ^ s[c]).rotate_left(12);
        s[a] = s[a].wrapping_add(s[b]);
        s[d] = (s[d] ^ s[a]).rotate_left(8);
        s[c] = s[c].wrapping_add(s[d]);
        s[b] = (s[b] ^ s[c]).rotate_left(7);
    }
    for _ in 0..10 {
        for i in 0..4 {
            quarter(state, i, i + 4, i + 8, i + 12);
        }
        for i in 0..4 {
            quarter(state, i, 4 + (i + 1) % 4, 8 + (i + 2) % 4, 12 + (i + 3) % 4);
        }
    }
}

fn main() {
    let mut rng = Xoshiro::new(42);
    let mut seen = [0u32; 10];
    for _ in 0..150_000 {
        seen[rng.below(10) as usize] += 1;
    }
    println!("{seen:?}");
    let mut buffer = vec![0u8; 800_000];
    rng.fill(&mut buffer);
    println!("{}", buffer.iter().map(|&b| b as u64).sum::<u64>());
    let mut state = [0u32; 16];
    for (i, s) in state.iter_mut().enumerate() {
        *s = i as u32;
    }
    for _ in 0..500 {
        mix(&mut state);
    }
    println!("{state:x?}");
    let mut deck: Vec<u32> = (0..150_000).collect();
    for i in (1..deck.len()).rev() {
        let j = rng.below(i as u32 + 1) as usize;
        deck.swap(i, j);
    }
    println!("{:?}", &deck[..8]);
}
