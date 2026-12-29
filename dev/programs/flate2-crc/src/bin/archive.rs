//! Compresses and checks a few files in memory.
use crc32fast::Hasher;
use flate2::read::{GzDecoder, ZlibDecoder};
use flate2::write::{GzEncoder, ZlibEncoder};
use flate2::{Compression, GzBuilder};
use memchr::{memchr, memchr_iter, memmem};
use std::io::{self, Read, Write};

fn pack(data: &[u8], level: Compression) -> io::Result<Vec<u8>> {
    let mut e = ZlibEncoder::new(Vec::new(), level);
    e.write_all(data)?;
    e.finish()
}
fn unpack(data: &[u8]) -> io::Result<Vec<u8>> {
    let mut out = Vec::new();
    ZlibDecoder::new(data).read_to_end(&mut out)?;
    Ok(out)
}

fn main() -> io::Result<()> {
    let text = "to be or not to be, that is the question\n".repeat(20);
    println!("{} bytes, crc {:08x}", text.len(), crc32fast::hash(text.as_bytes()));
    let mut h = Hasher::new();
    for part in text.as_bytes().chunks(100) {
        h.update(part);
    }
    println!("{:08x}", h.finalize());
    for level in [Compression::none(), Compression::fast(), Compression::best()] {
        let small = pack(text.as_bytes(), level)?;
        println!("level {}: smaller {} same {}", level.level(), small.len() < text.len() / 4, unpack(&small)? == text.as_bytes());
    }
    let mut gz = GzBuilder::new().filename("a.txt").mtime(0).write(Vec::new(), Compression::default());
    write!(gz, "hello {}", 42)?;
    let gz = gz.finish()?;
    let mut d = GzDecoder::new(&gz[..]);
    let mut s = String::new();
    d.read_to_string(&mut s)?;
    println!("{s:?} {:?}", d.header().and_then(|h| h.filename()).map(String::from_utf8_lossy));
    let mut plain = GzEncoder::new(Vec::new(), Compression::default());
    plain.write_all(b"x")?;
    let mut broken = plain.finish()?;
    let last = broken.len() - 5;
    broken[last] ^= 1;
    println!("{}", GzDecoder::new(&broken[..]).read_to_string(&mut s).unwrap_err());
    println!("{:?}", unpack(b"not zlib").map_err(|e| e.kind()));
    println!("{:?} {:?}", memchr(b'q', text.as_bytes()), memchr_iter(b'\n', text.as_bytes()).count());
    println!("{:?}", memmem::find_iter(text.as_bytes(), "to be").take(3).collect::<Vec<_>>());
    Ok(())
}
