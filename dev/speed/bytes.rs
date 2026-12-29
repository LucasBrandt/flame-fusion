// Loops over slices of bytes and byte strings, with indexes and with iterators.
fn count(text: &[u8], what: u8) -> usize {
    let mut n = 0;
    let mut i = 0;
    while i < text.len() {
        if text[i] == what {
            n += 1;
        }
        i += 1;
    }
    n
}

fn hex(bytes: &[u8]) -> Vec<u8> {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = Vec::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(DIGITS[(b >> 4) as usize]);
        out.push(DIGITS[(b & 15) as usize]);
    }
    out
}

fn base64(bytes: &[u8]) -> Vec<u8> {
    const LETTERS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = vec![0u8; bytes.len().div_ceil(3) * 4];
    let mut at = 0;
    for chunk in bytes.chunks(3) {
        let n = (chunk[0] as u32) << 16 | (*chunk.get(1).unwrap_or(&0) as u32) << 8 | *chunk.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            out[at + k] = if k <= chunk.len() { LETTERS[(n >> (18 - 6 * k) & 63) as usize] } else { b'=' };
        }
        at += 4;
    }
    out
}

fn find(text: &[u8], word: &[u8]) -> Option<usize> {
    (0..=text.len() - word.len()).find(|&i| &text[i..i + word.len()] == word)
}

fn fnv(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for b in bytes.iter() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn crc(table: &[u32; 256], bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0u32, |c, &b| table[((c ^ b as u32) & 0xff) as usize] ^ (c >> 8))
}

fn main() {
    let mut table = [0u32; 256];
    for i in 0..256u32 {
        let mut c = i;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb88320 ^ (c >> 1) } else { c >> 1 };
        }
        table[i as usize] = c;
    }
    let mut text: Vec<u8> = Vec::new();
    for i in 0..50_000u32 {
        text.extend_from_slice(b"some words ");
        text.push(b'a' + (i * i % 26) as u8);
    }
    text.extend_from_slice(b"needle");
    println!("{} {:?}", count(&text, b'o'), find(&text, b"needle"));
    println!("{:016x} {:08x}", fnv(&text), crc(&table, &text));
    let (h, b) = (hex(&text), base64(&text));
    println!("{} {} {:08x} {:08x}", h.len(), b.len(), crc(&table, &h), crc(&table, &b));
    let mut reversed = text.clone();
    let (mut i, mut j) = (0, reversed.len() - 1);
    while i < j {
        reversed.swap(i, j);
        i += 1;
        j -= 1;
    }
    println!("{:08x} {}", crc(&table, &reversed), text.iter().zip(&reversed).filter(|(a, b)| a == b).count());
}
