//! LZ77 with a hash chain matcher, followed by canonical Huffman coding of the token stream.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

#[derive(Default)]
struct BitWriter {
    bytes: Vec<u8>,
    acc: u64,
    n: u32,
}

impl BitWriter {
    fn put(&mut self, value: u32, bits: u32) {
        debug_assert!(bits == 32 || value < 1 << bits);
        self.acc |= (value as u64) << self.n;
        self.n += bits;
        while self.n >= 8 {
            self.bytes.push(self.acc as u8);
            self.acc >>= 8;
            self.n -= 8;
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.n > 0 {
            self.bytes.push(self.acc as u8);
        }
        self.bytes
    }
}

struct BitReader<'a> {
    bytes: std::slice::Iter<'a, u8>,
    acc: u64,
    n: u32,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Corrupt {
    Eof,
    Code,
    Distance(usize),
    Magic,
}

impl<'a> BitReader<'a> {
    fn new(b: &'a [u8]) -> Self {
        BitReader { bytes: b.iter(), acc: 0, n: 0 }
    }
    fn get(&mut self, bits: u32) -> Result<u32, Corrupt> {
        while self.n < bits {
            self.acc |= (*self.bytes.next().ok_or(Corrupt::Eof)? as u64) << self.n;
            self.n += 8;
        }
        let v = (self.acc & ((1u64 << bits) - 1)) as u32;
        self.acc >>= bits;
        self.n -= bits;
        Ok(v)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Token {
    Literal(u8),
    Match { len: u16, dist: u16 },
    End,
}

const MIN_MATCH: usize = 3;
const MAX_MATCH: usize = 258;
const WINDOW: usize = 1 << 12;

fn tokenize(data: &[u8]) -> Vec<Token> {
    let mut heads: HashMap<[u8; 3], usize> = HashMap::new();
    let mut prev = vec![usize::MAX; data.len()];
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < data.len() {
        let mut best = (0, 0);
        if let Some(key) = data.get(i..i + MIN_MATCH) {
            let key: [u8; 3] = key.try_into().unwrap();
            let mut cand = heads.get(&key).copied().unwrap_or(usize::MAX);
            let mut tries = 32;
            while cand != usize::MAX && i - cand <= WINDOW && tries > 0 {
                let len = data[cand..].iter().zip(&data[i..]).take(MAX_MATCH).take_while(|(a, b)| a == b).count();
                if len > best.0 {
                    best = (len, i - cand);
                }
                cand = prev[cand];
                tries -= 1;
            }
        }
        let step = if best.0 >= MIN_MATCH {
            tokens.push(Token::Match { len: best.0 as u16, dist: best.1 as u16 });
            best.0
        } else {
            tokens.push(Token::Literal(data[i]));
            1
        };
        for j in i..i + step {
            if j + MIN_MATCH <= data.len() {
                let key = [data[j], data[j + 1], data[j + 2]];
                if let Some(old) = heads.insert(key, j) {
                    prev[j] = old;
                }
            }
        }
        i += step;
    }
    tokens.push(Token::End);
    tokens
}

fn code_lengths(freq: &[u32]) -> Vec<u8> {
    enum Node {
        Leaf(usize),
        Inner(Box<Node>, Box<Node>),
    }
    fn walk(n: &Node, depth: u8, out: &mut [u8]) {
        match n {
            Node::Leaf(s) => out[*s] = depth.max(1),
            Node::Inner(a, b) => {
                walk(a, depth + 1, out);
                walk(b, depth + 1, out);
            }
        }
    }
    struct Item(u64, usize, Node);
    impl PartialEq for Item {
        fn eq(&self, o: &Self) -> bool {
            self.cmp(o).is_eq()
        }
    }
    impl Eq for Item {}
    impl PartialOrd for Item {
        fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(o))
        }
    }
    impl Ord for Item {
        fn cmp(&self, o: &Self) -> std::cmp::Ordering {
            (self.0, self.1).cmp(&(o.0, o.1))
        }
    }

    let mut heap: BinaryHeap<Reverse<Item>> = freq
        .iter()
        .enumerate()
        .filter(|&(_, &f)| f > 0)
        .map(|(s, &f)| Reverse(Item(f as u64, s, Node::Leaf(s))))
        .collect();
    let mut order = freq.len();
    while heap.len() > 1 {
        let (Reverse(a), Reverse(b)) = (heap.pop().unwrap(), heap.pop().unwrap());
        heap.push(Reverse(Item(a.0 + b.0, order, Node::Inner(Box::new(a.2), Box::new(b.2)))));
        order += 1;
    }
    let mut out = vec![0; freq.len()];
    if let Some(Reverse(Item(.., root))) = heap.pop() {
        walk(&root, 0, &mut out);
    }
    out
}

/// Canonical codes, bit-reversed so that they can be written LSB first.
fn canonical(lengths: &[u8]) -> Vec<u32> {
    let mut symbols: Vec<usize> = (0..lengths.len()).filter(|&s| lengths[s] > 0).collect();
    symbols.sort_by_key(|&s| (lengths[s], s));
    let mut codes = vec![0u32; lengths.len()];
    let mut code = 0u32;
    let mut last = 0u8;
    for s in symbols {
        let len = lengths[s];
        code <<= len - last;
        last = len;
        codes[s] = code.reverse_bits() >> (32 - len as u32);
        code += 1;
    }
    codes
}

struct Decoder(HashMap<(u8, u32), usize>);

impl Decoder {
    fn new(lengths: &[u8]) -> Self {
        let codes = canonical(lengths);
        Decoder(lengths.iter().zip(codes).enumerate().filter(|(_, (l, _))| **l > 0).map(|(s, (&l, c))| ((l, c), s)).collect())
    }
    fn read(&self, r: &mut BitReader) -> Result<usize, Corrupt> {
        let mut code = 0;
        for len in 1..=32u8 {
            code |= r.get(1)? << (len - 1);
            if let Some(&s) = self.0.get(&(len, code)) {
                return Ok(s);
            }
        }
        Err(Corrupt::Code)
    }
}

const SYMBOLS: usize = 256 + 1 + 9; // literals, end, length buckets

fn bucket(n: u16) -> (u32, u32) {
    let bits = 15 - n.leading_zeros().min(15);
    (bits, n as u32 - (1 << bits))
}

fn compress(data: &[u8]) -> Vec<u8> {
    let tokens = tokenize(data);
    let symbol = |t: &Token| match *t {
        Token::Literal(b) => b as usize,
        Token::End => 256,
        Token::Match { len, .. } => 257 + bucket(len).0 as usize,
    };
    let mut freq = [0u32; SYMBOLS];
    tokens.iter().for_each(|t| freq[symbol(t)] += 1);
    let lengths = code_lengths(&freq);
    let codes = canonical(&lengths);
    let mut w = BitWriter::default();
    w.put(0x7a4c, 16);
    // run-length coded table of code lengths
    for run in lengths.chunk_by(|a, b| a == b) {
        for part in run.chunks(64) {
            w.put(part[0] as u32, 5);
            w.put(part.len() as u32 - 1, 6);
        }
    }
    for t in &tokens {
        let s = symbol(t);
        w.put(codes[s], lengths[s] as u32);
        if let Token::Match { len, dist } = *t {
            let (bits, extra) = bucket(len);
            w.put(extra, bits);
            let (bits, extra) = bucket(dist);
            w.put(bits, 4);
            w.put(extra, bits);
        }
    }
    w.finish()
}

fn decompress(packed: &[u8]) -> Result<Vec<u8>, Corrupt> {
    let mut r = BitReader::new(packed);
    if r.get(16)? != 0x7a4c {
        return Err(Corrupt::Magic);
    }
    let mut lengths = Vec::with_capacity(SYMBOLS);
    while lengths.len() < SYMBOLS {
        let l = r.get(5)? as u8;
        let n = r.get(6)? as usize + 1;
        lengths.resize(lengths.len() + n, l);
    }
    if lengths.len() > SYMBOLS {
        return Err(Corrupt::Code);
    }
    let dec = Decoder::new(&lengths);
    let mut out: Vec<u8> = vec![];
    loop {
        match dec.read(&mut r)? {
            s @ 0..=255 => out.push(s as u8),
            256 => return Ok(out),
            s => {
                let bits = s as u32 - 257;
                let len = (1 << bits) + r.get(bits)? as usize;
                let bits = r.get(4)?;
                let dist = (1usize << bits) + r.get(bits)? as usize;
                let start = out.len().checked_sub(dist).ok_or(Corrupt::Distance(dist))?;
                for i in start..start + len {
                    out.push(out[i]);
                }
            }
        }
    }
}

fn entropy(data: &[u8]) -> f64 {
    let mut counts = [0usize; 256];
    for &b in data {
        counts[b as usize] += 1;
    }
    let n = data.len() as f64;
    counts.iter().filter(|&&c| c > 0).map(|&c| c as f64 / n).map(|p| -p * p.log2()).sum()
}

fn main() {
    let mut rng = 0x2545f491u32;
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    let samples: Vec<(&str, Vec<u8>)> = vec![
        ("empty", vec![]),
        ("one", b"x".to_vec()),
        ("run", vec![b'a'; 1000]),
        ("verse", b"Peter Piper picked a peck of pickled peppers; a peck of pickled peppers Peter Piper picked. If Peter Piper picked a peck of pickled peppers, where's the peck of pickled peppers Peter Piper picked?".to_vec()),
        ("noise", (0..400).map(|_| next() as u8).collect()),
        ("table", (0..150).flat_map(|i| format!("row {:03}; value={}\n", i, i * i % 97).into_bytes()).collect()),
        ("skewed", (0..800).map(|_| (next() & next() & next()) as u8 & 0x1f).collect()),
    ];
    for (name, data) in &samples {
        let tokens = tokenize(data);
        let (lit, mat) = tokens.iter().fold((0, 0), |(l, m), t| match t {
            Token::Literal(_) => (l + 1, m),
            Token::Match { .. } => (l, m + 1),
            Token::End => (l, m),
        });
        let packed = compress(data);
        let back = decompress(&packed);
        println!(
            "{name:<7}{:>5} -> {:>4} bytes  {lit:>4} literals {mat:>3} matches  entropy {:.4}  {}",
            data.len(), packed.len(), entropy(data), if back.as_deref() == Ok(&data[..]) { "ok" } else { "BROKEN" }
        );
    }

    println!("{:?}", tokenize(b"abcabcabcabcx"));
    let lengths = code_lengths(&[45, 13, 12, 16, 9, 5, 0]);
    let codes = canonical(&lengths);
    for (s, (l, c)) in lengths.iter().zip(&codes).enumerate() {
        println!("  {}: {:0w$b}", (b'a' + s as u8) as char, c, w = *l as usize);
    }

    let packed = compress(&samples[3].1);
    println!("{:02x?}", &packed[..12]);
    println!("{:?}", decompress(&packed[..packed.len() - 3]));
    println!("{:?}", decompress(&packed[1..]));
    println!("{:?}", decompress(&[]));
    let mut outcomes: HashMap<String, usize> = HashMap::new();
    for i in 40..packed.len() {
        let mut p = packed.clone();
        p[i] ^= 0x55;
        let key = match decompress(&p) {
            Ok(v) if v == samples[3].1 => "unnoticed".to_string(),
            Ok(_) => "wrong text".into(),
            Err(Corrupt::Distance(_)) => "distance".into(),
            Err(e) => format!("{e:?}"),
        };
        *outcomes.entry(key).or_insert(0) += 1;
    }
    let mut outcomes: Vec<_> = outcomes.into_iter().collect();
    outcomes.sort();
    println!("{outcomes:?}");
}
