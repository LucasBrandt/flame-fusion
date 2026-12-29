// A tiny ustar implementation working on any Read / Write.
use std::collections::BTreeMap;
use std::io::{self, BufReader, Cursor, ErrorKind, Read, Seek, SeekFrom, Write};

const BLOCK: usize = 512;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Directory,
    Symlink(String),
}

#[derive(Clone, Debug)]
pub struct Header {
    pub path: String,
    pub mode: u32,
    pub size: u64,
    pub mtime: u64,
    pub kind: EntryKind,
}

impl Header {
    pub fn file(path: impl Into<String>, size: u64) -> Self {
        Header { path: path.into(), mode: 0o644, size, mtime: 1_700_000_000, kind: EntryKind::File }
    }

    pub fn directory(path: &str) -> Self {
        Self { mode: 0o755, kind: EntryKind::Directory, ..Self::file(path, 0) }
    }

    fn to_block(&self) -> io::Result<[u8; BLOCK]> {
        let mut block = [0u8; BLOCK];
        let (prefix, name) = split_path(&self.path)?;
        block[..name.len()].copy_from_slice(name.as_bytes());
        put_octal(&mut block[100..108], self.mode as u64);
        put_octal(&mut block[108..116], 1000);
        put_octal(&mut block[116..124], 1000);
        put_octal(&mut block[124..136], self.size);
        put_octal(&mut block[136..148], self.mtime);
        block[148..156].fill(b' ');
        block[156] = match &self.kind {
            EntryKind::File => b'0',
            EntryKind::Symlink(target) => {
                block[157..157 + target.len()].copy_from_slice(target.as_bytes());
                b'2'
            }
            EntryKind::Directory => b'5',
        };
        block[257..265].copy_from_slice(b"ustar\x0000");
        block[345..345 + prefix.len()].copy_from_slice(prefix.as_bytes());
        let sum: u32 = block.iter().map(|&b| b as u32).sum();
        let text = format!("{:06o}\0 ", sum);
        block[148..156].copy_from_slice(text.as_bytes());
        Ok(block)
    }

    fn from_block(block: &[u8; BLOCK]) -> io::Result<Option<Header>> {
        if block.iter().all(|b| *b == 0) {
            return Ok(None);
        }
        let stored = get_octal(&block[148..156])?;
        let sum: u64 = block
            .iter()
            .enumerate()
            .map(|(i, &b)| if (148..156).contains(&i) { 32 } else { b as u64 })
            .sum();
        if stored != sum {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("header checksum mismatch: {stored:o} vs {sum:o}"),
            ));
        }
        let name = c_str(&block[0..100]);
        let prefix = c_str(&block[345..500]);
        let path = if prefix.is_empty() { name } else { prefix + "/" + &name };
        let kind = match block[156] {
            b'0' | 0 => EntryKind::File,
            b'2' => EntryKind::Symlink(c_str(&block[157..257])),
            b'5' => EntryKind::Directory,
            t => return Err(io::Error::other(format!("unknown entry type {:?}", t as char))),
        };
        Ok(Some(Header {
            path,
            mode: get_octal(&block[100..108])? as u32,
            size: get_octal(&block[124..136])?,
            mtime: get_octal(&block[136..148])?,
            kind,
        }))
    }
}

fn split_path(path: &str) -> io::Result<(&str, &str)> {
    if path.len() <= 100 {
        return Ok(("", path));
    }
    path.match_indices('/')
        .map(|(i, _)| (&path[..i], &path[i + 1..]))
        .find(|(p, n)| p.len() <= 155 && n.len() <= 100)
        .ok_or_else(|| io::Error::new(ErrorKind::InvalidInput, "path too long"))
}

fn put_octal(field: &mut [u8], value: u64) {
    let width = field.len() - 1;
    let text = format!("{:0width$o}", value);
    field[..width].copy_from_slice(text.as_bytes());
    field[width] = 0;
}

fn get_octal(field: &[u8]) -> io::Result<u64> {
    let text = std::str::from_utf8(field).map_err(|e| io::Error::new(ErrorKind::InvalidData, e))?;
    let text = text.trim_matches(|c: char| c == '\0' || c == ' ');
    if text.is_empty() {
        return Ok(0);
    }
    u64::from_str_radix(text, 8).map_err(|e| io::Error::new(ErrorKind::InvalidData, e))
}

fn c_str(field: &[u8]) -> String {
    let end = field.iter().position(|&b| b == 0).unwrap_or(field.len());
    String::from_utf8_lossy(&field[..end]).into_owned()
}

pub struct Builder<W: Write> {
    out: W,
    entries: usize,
}

impl<W: Write> Builder<W> {
    pub fn new(out: W) -> Self {
        Builder { out, entries: 0 }
    }

    pub fn append<R: Read>(&mut self, header: &Header, mut data: R) -> io::Result<()> {
        self.out.write_all(&header.to_block()?)?;
        let written = io::copy(&mut data, &mut self.out)?;
        if written != header.size {
            return Err(io::Error::new(
                ErrorKind::UnexpectedEof,
                format!("{}: header says {} bytes, got {}", header.path, header.size, written),
            ));
        }
        let pad = (BLOCK - written as usize % BLOCK) % BLOCK;
        self.out.write_all(&[0; BLOCK][..pad])?;
        self.entries += 1;
        Ok(())
    }

    pub fn finish(mut self) -> io::Result<W> {
        self.out.write_all(&[0u8; 2 * BLOCK])?;
        self.out.flush()?;
        Ok(self.out)
    }
}

pub struct Archive<R> {
    input: R,
    left: u64,
    pad: u64,
}

pub struct Entry<'a, R: Read> {
    pub header: Header,
    archive: &'a mut Archive<R>,
}

impl<R: Read> Archive<R> {
    pub fn new(input: R) -> Self {
        Archive { input, left: 0, pad: 0 }
    }

    pub fn next_entry(&mut self) -> io::Result<Option<Entry<'_, R>>> {
        let skip = self.left + self.pad;
        io::copy(&mut self.input.by_ref().take(skip), &mut io::sink())?;
        let mut block = [0u8; BLOCK];
        self.input.read_exact(&mut block)?;
        match Header::from_block(&block)? {
            None => Ok(None),
            Some(header) => {
                self.left = header.size;
                self.pad = (BLOCK as u64 - header.size % BLOCK as u64) % BLOCK as u64;
                Ok(Some(Entry { header, archive: self }))
            }
        }
    }
}

impl<R: Read> Read for Entry<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let want = buf.len().min(self.archive.left as usize);
        let n = self.archive.input.read(&mut buf[..want])?;
        self.archive.left -= n as u64;
        Ok(n)
    }
}

/// Hands out at most `step` bytes per call, to shake out short reads.
struct Dribble<R> {
    inner: R,
    step: usize,
    calls: usize,
}

impl<R: Read> Read for Dribble<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.calls += 1;
        let n = buf.len().min(self.step);
        self.inner.read(&mut buf[..n])
    }
}

fn mode_string(kind: &EntryKind, mode: u32) -> String {
    let mut s = String::with_capacity(10);
    s.push(match kind {
        EntryKind::File => '-',
        EntryKind::Directory => 'd',
        EntryKind::Symlink(_) => 'l',
    });
    for shift in (0..3).rev() {
        let bits = mode >> (shift * 3);
        for (mask, c) in [(4, 'r'), (2, 'w'), (1, 'x')] {
            s.push(if bits & mask != 0 { c } else { '-' });
        }
    }
    s
}

fn build() -> io::Result<Vec<u8>> {
    let mut b = Builder::new(Cursor::new(Vec::new()));
    b.append(&Header::directory("project/"), io::empty())?;
    let readme = "# Project\n\nNothing to see here.\n";
    b.append(&Header::file("project/README.md", readme.len() as u64), readme.as_bytes())?;
    let big: Vec<u8> = (0..1500u32).map(|i| (i * i % 251) as u8).collect();
    b.append(&Header { mode: 0o600, ..Header::file("project/data.bin", 1500) }, &big[..])?;
    let deep = format!("project/{}/leaf.txt", vec!["directory"; 12].join("/"));
    b.append(&Header::file(deep, 4), &b"leaf"[..])?;
    let link = Header { mode: 0o777, kind: EntryKind::Symlink("README.md".into()), ..Header::file("project/link", 0) };
    b.append(&link, io::empty())?;
    println!("{} entries", b.entries);
    let mut cursor = b.finish()?;
    let end = cursor.seek(SeekFrom::End(0))?;
    println!("{end} bytes, {} blocks", end / BLOCK as u64);
    Ok(cursor.into_inner())
}

fn list<R: Read>(input: R) -> io::Result<BTreeMap<String, u64>> {
    let mut archive = Archive::new(input);
    let mut sums = BTreeMap::new();
    while let Some(mut entry) = archive.next_entry()? {
        let h = entry.header.clone();
        print!("{} {:>6} {}", mode_string(&h.kind, h.mode), h.size, h.path);
        if let EntryKind::Symlink(t) = &h.kind {
            print!(" -> {t}");
        }
        println!();
        if h.path.ends_with(".md") {
            let mut text = String::new();
            entry.read_to_string(&mut text)?;
            for line in text.lines().filter(|l| !l.is_empty()) {
                println!("    | {line}");
            }
        } else if h.path.ends_with(".bin") {
            // read part only: the archive has to skip the rest
            let mut part = [0u8; 700];
            entry.read_exact(&mut part)?;
            sums.insert(h.path, part.iter().map(|&b| u64::from(b)).sum());
        }
    }
    Ok(sums)
}

fn main() -> io::Result<()> {
    let bytes = build()?;
    println!("{:?}", list(&bytes[..])?);

    let mut slow = Dribble { inner: BufReader::with_capacity(64, Cursor::new(&bytes)), step: 7, calls: 0 };
    let sums = list(&mut slow)?;
    println!("{sums:?} after dribbling (more than 100 calls: {})", slow.calls > 100);

    let mut broken = bytes.clone();
    broken[BLOCK + 3] ^= 1;
    if let Err(e) = list(broken.as_slice()) {
        println!("{:?}: {}", e.kind(), e);
    }
    match list(&bytes[..BLOCK * 4 + 100]) {
        Err(e) if e.kind() == ErrorKind::UnexpectedEof => println!("eof: {e}"),
        other => println!("?? {other:?}"),
    }

    let mut b = Builder::new(io::sink());
    let e = b.append(&Header::file("short", 10), &b"abc"[..]).unwrap_err();
    println!("{e}");
    let e = b.append(&Header::file("x".repeat(300), 0), io::empty()).unwrap_err();
    println!("{:?} {e}", e.kind());
    let mut junk = [0u8; BLOCK];
    junk[148..152].copy_from_slice(b"12z4");
    println!("{}", Header::from_block(&junk).unwrap_err());
    list(&bytes[..1])?;
    println!("not reached");
    Ok(())
}
