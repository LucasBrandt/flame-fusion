//! Encodes and decodes length-prefixed frames.
use byteorder::{BigEndian, ByteOrder, LittleEndian, ReadBytesExt, WriteBytesExt};
use bytes::{Buf, BufMut, Bytes, BytesMut};
use std::io::{self, Cursor, ErrorKind};

#[derive(Debug, Clone, PartialEq)]
enum Frame {
    Ping(u64),
    Text(String),
    Data { stream: u16, body: Bytes },
}

impl Frame {
    fn encode(&self, out: &mut BytesMut) {
        let at = out.len();
        out.put_u32(0);
        match self {
            Frame::Ping(n) => {
                out.put_u8(1);
                out.put_u64(*n);
            }
            Frame::Text(s) => {
                out.put_u8(2);
                out.put_slice(s.as_bytes());
            }
            Frame::Data { stream, body } => {
                out.put_u8(3);
                out.put_u16_le(*stream);
                out.extend_from_slice(body);
            }
        }
        let len = (out.len() - at - 4) as u32;
        out[at..at + 4].copy_from_slice(&len.to_be_bytes());
    }
    fn decode(buf: &mut BytesMut) -> Result<Option<Frame>, String> {
        if buf.len() < 4 {
            return Ok(None);
        }
        let len = (&buf[..4]).get_u32() as usize;
        if buf.len() < 4 + len {
            return Ok(None);
        }
        buf.advance(4);
        let mut body = buf.split_to(len).freeze();
        Ok(Some(match body.get_u8() {
            1 => Frame::Ping(body.get_u64()),
            2 => Frame::Text(String::from_utf8(body.to_vec()).map_err(|e| e.to_string())?),
            3 => Frame::Data { stream: body.get_u16_le(), body },
            other => return Err(format!("unknown frame {other}")),
        }))
    }
}

fn header() -> io::Result<()> {
    let mut out = vec![];
    out.write_u16::<BigEndian>(0xCAFE)?;
    out.write_i32::<LittleEndian>(-2)?;
    out.write_f32::<BigEndian>(1.5)?;
    println!("{out:02x?}");
    let mut r = Cursor::new(&out);
    println!("{:x} {} {}", r.read_u16::<BigEndian>()?, r.read_i32::<LittleEndian>()?, r.read_f32::<BigEndian>()?);
    match r.read_u8() {
        Err(e) if e.kind() == ErrorKind::UnexpectedEof => println!("end: {e}"),
        other => println!("{other:?}"),
    }
    println!("{} {}", BigEndian::read_u24(&out[..3]), LittleEndian::read_u16(&out));
    Ok(())
}

fn main() -> io::Result<()> {
    let frames = [Frame::Ping(7), Frame::Text("héllo".into()), Frame::Data { stream: 258, body: Bytes::from_static(b"\x00\x01raw") }];
    let mut wire = BytesMut::with_capacity(64);
    frames.iter().for_each(|f| f.encode(&mut wire));
    println!("{} {:?}", wire.len(), &wire[..13]);
    let mut buf = BytesMut::new();
    let mut seen = Vec::new();
    for chunk in wire.chunks(9) {
        buf.extend_from_slice(chunk);
        while let Some(f) = Frame::decode(&mut buf).unwrap() {
            println!("after {} bytes left: {f:?}", buf.len());
            seen.push(f);
        }
    }
    println!("{}", seen == frames);
    let mut bad = BytesMut::from(&[0, 0, 0, 1, 9][..]);
    println!("{:?}", Frame::decode(&mut bad));
    let b = Bytes::from("hello world");
    println!("{:?} {:?} {}", b.slice(6..), b.clone().split_off(5), b == "hello world");
    header()
}
