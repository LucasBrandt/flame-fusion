//! Binary decoding: a chunked container, bit fields, and streaming input.
use nom::bits::{bits, complete::take as take_bits};
use nom::bytes::complete::{tag, take, take_till};
use nom::bytes::streaming;
use nom::combinator::{complete, flat_map, map, map_opt, map_res, rest, verify};
use nom::error::{Error, ErrorKind};
use nom::multi::{fill, length_count, length_data, length_value, many0, many_till};
use nom::number::complete::{be_f32, be_i16, be_u16, be_u24, be_u32, be_u8, le_u16, le_u32};
use nom::sequence::{pair, terminated};
use nom::{Err, IResult, Needed, Parser};
type Bytes<'a> = &'a [u8];

#[derive(Debug, PartialEq)]
enum Chunk<'a> {
    Header { width: u32, height: u16, flags: Flags },
    Text { key: &'a str, value: &'a str },
    Points(Vec<(i16, i16)>),
    Samples { rate: f32, data: [u16; 3] },
    Unknown { kind: [u8; 4], len: usize },
    End,
}

#[derive(Debug, PartialEq)]
struct Flags { version: u8, compressed: bool, level: u16 }

fn flags(i: Bytes) -> IResult<Bytes, Flags> {
    bits::<_, _, Error<(Bytes, usize)>, _, _>(map(
        (take_bits(3usize), take_bits(1usize), take_bits(12usize)),
        |(version, compressed, level): (u8, u8, u16)| Flags { version, compressed: compressed == 1, level },
    ))
    .parse(i)
}

fn cstr(i: Bytes) -> IResult<Bytes, &str> {
    map_res(terminated(take_till(|b| b == 0), tag(&[0u8][..])), std::str::from_utf8).parse(i)
}

fn body<'a>(kind: [u8; 4], i: Bytes<'a>) -> IResult<Bytes<'a>, Chunk<'a>> {
    match &kind {
        b"HEAD" => map((be_u24, le_u16, flags), |(width, height, flags)| Chunk::Header { width, height, flags }).parse(i),
        b"TEXT" => map((cstr, map_res(rest, std::str::from_utf8)), |(key, value)| Chunk::Text { key, value }).parse(i),
        b"PNTS" => map(length_count(be_u8, pair(be_i16, be_i16)), Chunk::Points).parse(i),
        b"SMPL" => {
            let (i, rate) = verify(be_f32, |r| r.is_finite()).parse(i)?;
            let mut data = [0; 3];
            let (i, ()) = fill(be_u16, &mut data).parse(i)?;
            Ok((i, Chunk::Samples { rate, data }))
        }
        b"DONE" => Ok((i, Chunk::End)),
        _ => map(rest, |r: Bytes| Chunk::Unknown { kind, len: r.len() }).parse(i),
    }
}

fn chunk(i: Bytes) -> IResult<Bytes, Chunk> {
    let (i, kind) = map_opt(take(4usize), |b: Bytes| b.try_into().ok()).parse(i)?;
    let (i, (chunk, trailing)) = length_value(be_u16, pair(move |i| body(kind, i), rest)).parse(i)?;
    if trailing.is_empty() { Ok((i, chunk)) } else { Err(Err::Failure(Error::new(trailing, ErrorKind::Eof))) }
}

fn file(i: Bytes) -> IResult<Bytes, (u16, Vec<Chunk>)> {
    let (i, _) = tag(&b"\x89BOX"[..]).parse(i)?;
    let (i, version) = verify(be_u16, |v| (1..=2).contains(v)).parse(i)?;
    let (i, (chunks, _)) = many_till(chunk, verify(chunk, |c| *c == Chunk::End)).parse(i)?;
    Ok((i, (version, chunks)))
}

fn push(out: &mut Vec<u8>, kind: &[u8; 4], body: &[u8]) {
    out.extend_from_slice(kind);
    out.extend_from_slice(&(body.len() as u16).to_be_bytes());
    out.extend_from_slice(body);
}

fn describe<T: std::fmt::Debug>(label: &str, r: IResult<Bytes, T>) {
    match r {
        Ok((rest, v)) => println!("{label}: {v:?} rest={rest:02x?}"),
        Err(Err::Incomplete(Needed::Size(n))) => println!("{label}: need {n} more"),
        Err(Err::Incomplete(Needed::Unknown)) => println!("{label}: need more"),
        Err(Err::Error(e)) => println!("{label}: error {:?} with {} bytes left", e.code, e.input.len()),
        Err(Err::Failure(e)) => println!("{label}: FAILURE {:?} at {:02x?}", e.code, e.input),
    }
}

fn main() {
    let mut good = b"\x89BOX\x00\x02".to_vec();
    push(&mut good, b"HEAD", &[0x01, 0x00, 0x02, 0x10, 0x00, 0b0101_0001, 0xff]);
    push(&mut good, b"TEXT", "title\0Caf\u{e9}".as_bytes());
    push(&mut good, b"PNTS", &[2, 0, 1, 0xff, 0xfe, 0x7f, 0xff, 0x80, 0]);
    push(&mut good, b"SMPL", &[0x47, 0x2c, 0x44, 0, 0, 1, 1, 0, 0xff, 0xff]);
    push(&mut good, b"zzZZ", &[9; 5]);
    let before_end = good.len();
    push(&mut good, b"DONE", &[]);
    good.extend(b"!!");
    let (left, (version, chunks)) = file(&good).unwrap();
    println!("version {version}, trailer {:?}", std::str::from_utf8(left));
    chunks.iter().for_each(|c| println!("  {c:?}"));
    println!("-- damaged files");
    describe("bad magic", file(b"\x89BOY\x00\x01"));
    describe("truncated", file(&good[..before_end - 2]));
    let mut long = b"\x89BOX\x00\x01".to_vec();
    push(&mut long, b"PNTS", &[1, 0, 0, 0, 0, 0xaa, 0xbb]);
    describe("trailing bytes", file(&long));
    println!("-- numbers and lengths");
    let data = [1u8, 2, 3, 4, 5, 6, 7, 8];
    describe("be_u32/le_u32", (be_u32, le_u32).parse(&data[..]));
    describe("many0", many0(complete(be_u24)).parse(&data[..]));
    describe("flat_map", flat_map(be_u8, |n| take(n * 2)).parse(&data[2..]));
    println!("-- streaming");
    for input in [&b""[..], b"\x00\x04p", b"\x00\x04pong", b"\x00\x02okmore"] {
        describe("  frame", length_data(nom::number::streaming::be_u16).parse(input));
    }
    describe("  tag", streaming::tag(&b"HELLO"[..]).parse(&b"HEL"[..]));
    let (_, (_, chunks)) = file(&long).expect("intact file");
    println!("not printed: {chunks:?}");
}
