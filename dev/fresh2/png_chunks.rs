//! Writes a small PNG by hand (stored deflate blocks), reads it back and reports on damage.

use std::fmt;

const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

const fn make_crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut n = 0;
    while n < 256 {
        let mut c = n as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
            k += 1;
        }
        table[n] = c;
        n += 1;
    }
    table
}

static CRC_TABLE: [u32; 256] = make_crc_table();

fn crc32(parts: &[&[u8]]) -> u32 {
    let mut c = !0u32;
    for part in parts {
        for &b in *part {
            c = CRC_TABLE[((c ^ b as u32) & 0xff) as usize] ^ (c >> 8);
        }
    }
    !c
}

fn adler32(data: &[u8]) -> u32 {
    const MOD: u32 = 65521;
    let (mut a, mut b) = (1u32, 0u32);
    for chunk in data.chunks(5552) {
        for &x in chunk {
            a += u32::from(x);
            b += a;
        }
        a %= MOD;
        b %= MOD;
    }
    (b << 16) | a
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum ColorType {
    Gray = 0,
    Rgb = 2,
    Rgba = 6,
}

impl ColorType {
    fn channels(self) -> usize {
        match self {
            ColorType::Gray => 1,
            ColorType::Rgb => 3,
            ColorType::Rgba => 4,
        }
    }
}

impl TryFrom<u8> for ColorType {
    type Error = PngError;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            0 => Self::Gray,
            2 => Self::Rgb,
            6 => Self::Rgba,
            other => return Err(PngError::UnsupportedColor(other)),
        })
    }
}

#[derive(Debug, PartialEq)]
enum PngError {
    BadSignature,
    Truncated { wanted: usize, have: usize },
    BadCrc { kind: [u8; 4], stored: u32, computed: u32 },
    UnsupportedColor(u8),
    MissingHeader,
    BadZlib(&'static str),
    BadFilter { row: usize, filter: u8 },
}

impl fmt::Display for PngError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PngError::BadSignature => f.write_str("not a PNG file"),
            PngError::Truncated { wanted, have } => {
                write!(f, "truncated: wanted {wanted} bytes, have {have}")
            }
            PngError::BadCrc { kind, stored, computed } => write!(
                f,
                "bad CRC in {}: stored {:08x}, computed {:08x}",
                String::from_utf8_lossy(kind),
                stored,
                computed
            ),
            PngError::UnsupportedColor(c) => write!(f, "unsupported colour type {}", c),
            PngError::MissingHeader => write!(f, "no IHDR chunk"),
            PngError::BadZlib(why) => write!(f, "zlib: {why}"),
            PngError::BadFilter { row, filter } => write!(f, "row {row}: unknown filter {filter}"),
        }
    }
}

impl std::error::Error for PngError {}

struct Image {
    width: u32,
    height: u32,
    color: ColorType,
    pixels: Vec<u8>,
}

impl Image {
    fn new(width: u32, height: u32, color: ColorType, f: impl Fn(u32, u32) -> [u8; 4]) -> Image {
        let mut pixels = Vec::with_capacity(width as usize * height as usize * color.channels());
        for y in 0..height {
            for x in 0..width {
                let px = f(x, y);
                pixels.extend_from_slice(&px[..color.channels()]);
            }
        }
        Image { width, height, color, pixels }
    }

    fn stride(&self) -> usize {
        self.width as usize * self.color.channels()
    }
}

fn write_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend((data.len() as u32).to_be_bytes());
    out.extend(kind);
    out.extend(data);
    out.extend(crc32(&[kind, data]).to_be_bytes());
}

fn paeth(a: u8, b: u8, c: u8) -> u8 {
    let p = a as i16 + b as i16 - c as i16;
    let (pa, pb, pc) = ((p - a as i16).abs(), (p - b as i16).abs(), (p - c as i16).abs());
    if pa <= pb && pa <= pc {
        a
    } else if pb <= pc {
        b
    } else {
        c
    }
}

fn apply_filter(filter: u8, row: &[u8], prev: &[u8], bpp: usize) -> Vec<u8> {
    row.iter()
        .enumerate()
        .map(|(i, &x)| {
            let a = if i >= bpp { row[i - bpp] } else { 0 };
            let b = prev[i];
            let c = if i >= bpp { prev[i - bpp] } else { 0 };
            let predicted = match filter {
                0 => 0,
                1 => a,
                2 => b,
                3 => ((a as u16 + b as u16) / 2) as u8,
                4 => paeth(a, b, c),
                _ => unreachable!(),
            };
            x.wrapping_sub(predicted)
        })
        .collect()
}

fn cost(row: &[u8]) -> u64 {
    row.iter().map(|&b| (b as i8).unsigned_abs() as u64).sum()
}

fn encode(img: &Image) -> (Vec<u8>, Vec<u8>) {
    let mut raw = Vec::new();
    let mut chosen = Vec::new();
    let zero = vec![0u8; img.stride()];
    let mut prev: &[u8] = &zero;
    for row in img.pixels.chunks_exact(img.stride()) {
        let (filter, bytes) = (0..5u8)
            .map(|f| (f, apply_filter(f, row, prev, img.color.channels())))
            .min_by_key(|(f, r)| (cost(r), *f))
            .unwrap();
        chosen.push(filter);
        raw.push(filter);
        raw.extend(bytes);
        prev = row;
    }

    let mut z = vec![0x78, 0x01];
    let mut blocks = raw.chunks(200).peekable();
    while let Some(block) = blocks.next() {
        z.push(if blocks.peek().is_none() { 1 } else { 0 });
        let len = block.len() as u16;
        z.extend_from_slice(&len.to_le_bytes());
        z.extend_from_slice(&(!len).to_le_bytes());
        z.extend_from_slice(block);
    }
    z.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut out = SIGNATURE.to_vec();
    let mut ihdr = Vec::new();
    ihdr.extend(img.width.to_be_bytes());
    ihdr.extend(img.height.to_be_bytes());
    ihdr.extend([8, img.color as u8, 0, 0, 0]);
    write_chunk(&mut out, b"IHDR", &ihdr);
    write_chunk(&mut out, b"tEXt", b"Comment\0made by hand");
    write_chunk(&mut out, b"IDAT", &z);
    write_chunk(&mut out, b"IEND", &[]);
    (out, chosen)
}

fn take<'a>(input: &mut &'a [u8], n: usize) -> Result<&'a [u8], PngError> {
    if input.len() < n {
        return Err(PngError::Truncated { wanted: n, have: input.len() });
    }
    let (head, tail) = input.split_at(n);
    *input = tail;
    Ok(head)
}

fn take_u32(input: &mut &[u8]) -> Result<u32, PngError> {
    take(input, 4).map(|b| u32::from_be_bytes(b.try_into().unwrap()))
}

fn inflate_stored(mut z: &[u8]) -> Result<Vec<u8>, PngError> {
    let head = take(&mut z, 2)?;
    if u16::from_be_bytes([head[0], head[1]]) % 31 != 0 {
        return Err(PngError::BadZlib("header check"));
    }
    let mut out = vec![];
    loop {
        let flags = take(&mut z, 1)?[0];
        if flags >> 1 != 0 {
            return Err(PngError::BadZlib("only stored blocks are supported"));
        }
        let len = u16::from_le_bytes(take(&mut z, 2)?.try_into().unwrap());
        let nlen = u16::from_le_bytes(take(&mut z, 2)?.try_into().unwrap());
        if len != !nlen {
            return Err(PngError::BadZlib("length check"));
        }
        out.extend_from_slice(take(&mut z, len as usize)?);
        if flags & 1 == 1 {
            break;
        }
    }
    if take_u32(&mut z)? != adler32(&out) {
        return Err(PngError::BadZlib("adler32 mismatch"));
    }
    Ok(out)
}

fn decode(mut input: &[u8], verbose: bool) -> Result<Image, PngError> {
    if take(&mut input, 8)? != SIGNATURE {
        return Err(PngError::BadSignature);
    }
    let mut header: Option<(u32, u32, ColorType)> = None;
    let mut z = Vec::new();
    loop {
        let len = take_u32(&mut input)? as usize;
        let kind: [u8; 4] = take(&mut input, 4)?.try_into().unwrap();
        let data = take(&mut input, len)?;
        let stored = take_u32(&mut input)?;
        let computed = crc32(&[&kind, data]);
        if stored != computed {
            return Err(PngError::BadCrc { kind, stored, computed });
        }
        if verbose {
            println!("  {:<4} {:>5} bytes  crc {:08x}", kind.escape_ascii().to_string(), len, stored);
        }
        match &kind {
            b"IHDR" => {
                let mut d = data;
                let w = take_u32(&mut d)?;
                let h = take_u32(&mut d)?;
                let rest = take(&mut d, 5)?;
                header = Some((w, h, rest[1].try_into()?));
            }
            b"IDAT" => z.extend_from_slice(data),
            b"IEND" => break,
            [first, ..] if first.is_ascii_lowercase() => {
                if verbose {
                    let text: Vec<_> = data.split(|&b| b == 0).map(String::from_utf8_lossy).collect();
                    println!("       {:?}", text);
                }
            }
            _ => {}
        }
    }
    let (width, height, color) = header.ok_or(PngError::MissingHeader)?;
    let raw = inflate_stored(&z)?;
    let bpp = color.channels();
    let stride = width as usize * bpp;
    let mut pixels: Vec<u8> = Vec::with_capacity(stride * height as usize);
    for (y, line) in raw.chunks(stride + 1).enumerate() {
        let filter = line[0];
        for (i, &x) in line[1..].iter().enumerate() {
            let at = pixels.len();
            let a = if i >= bpp { pixels[at - bpp] } else { 0 };
            let b = if y > 0 { pixels[at - stride] } else { 0 };
            let c = if y > 0 && i >= bpp { pixels[at - stride - bpp] } else { 0 };
            let p = match filter {
                0 => 0,
                1 => a,
                2 => b,
                3 => ((a as u16 + b as u16) >> 1) as u8,
                4 => paeth(a, b, c),
                filter => return Err(PngError::BadFilter { row: y, filter }),
            };
            pixels.push(x.wrapping_add(p));
        }
    }
    Ok(Image { width, height, color, pixels })
}

fn main() {
    println!("crc32(\"123456789\") = {:#010x}", crc32(&[b"1234", b"56789"]));
    println!("adler32(\"Wikipedia\") = {:#010x}", adler32(b"Wikipedia"));

    let gradient = Image::new(16, 9, ColorType::Rgb, |x, y| [(x * 16) as u8, (y * 28) as u8, 128, 0]);
    let circle = Image::new(12, 12, ColorType::Gray, |x, y| {
        let (dx, dy) = (x as i32 * 2 - 11, y as i32 * 2 - 11);
        [if dx * dx + dy * dy < 100 { 255 } else { 0 }; 4]
    });
    let noise = Image::new(7, 5, ColorType::Rgba, |x, y| {
        (x.wrapping_mul(2654435761) % 251).wrapping_add(y.wrapping_mul(40503)).to_le_bytes()
    });

    for (name, img) in [("gradient", &gradient), ("circle", &circle), ("noise", &noise)] {
        let (bytes, filters) = encode(img);
        println!("{name}: {}x{} {:?}, {} bytes, filters {:?}", img.width, img.height, img.color, bytes.len(), filters);
        match decode(&bytes, true) {
            Ok(back) => println!("  round trip ok: {}", back.pixels == img.pixels && back.color == img.color),
            Err(e) => println!("  failed: {e}"),
        }
    }

    let (good, _) = encode(&circle);
    let damage: [(&str, Box<dyn Fn(&mut Vec<u8>)>); 5] = [
        ("signature", Box::new(|b| b[1] = b'J')),
        ("flipped bit", Box::new(|b| b[20] ^= 0x10)),
        ("cut short", Box::new(|b| b.truncate(b.len() / 2))),
        ("colour type", Box::new(|b| {
            b[25] = 3;
            let crc = crc32(&[&b[12..29]]);
            b[29..33].copy_from_slice(&crc.to_be_bytes());
        })),
        ("no trailer", Box::new(|b| {
            b.drain(b.len() - 12..);
        })),
    ];
    for (what, f) in damage.iter() {
        let mut bad = good.clone();
        f(&mut bad);
        match decode(&bad, false) {
            Ok(_) => println!("{what}: accepted"),
            Err(e) => println!("{what}: {e} / {e:?}"),
        }
    }

    println!("{}", circle.pixels.chunks(12).map(|r| r.iter().map(|&p| if p > 0 { '#' } else { '.' }).collect::<String>()).collect::<Vec<_>>().join("\n"));
}
