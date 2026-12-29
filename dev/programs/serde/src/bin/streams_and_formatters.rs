//! Writers, readers, custom formatters and the StreamDeserializer.
use serde::ser::{SerializeMap, SerializeSeq};
use serde::{Deserialize, Serialize, Serializer as _};
use serde_json::ser::{CompactFormatter, Formatter, PrettyFormatter};
use serde_json::{Deserializer, Serializer, Value};
use std::io::{self, BufReader, Cursor, Write};

#[derive(Debug, Serialize, Deserialize)]
struct Event {
    id: u32,
    kind: String,
    #[serde(default)]
    data: Vec<f32>,
}

/// Puts a space after ':' and ',' but keeps everything on one line.
struct SpacedFormatter;

impl Formatter for SpacedFormatter {
    fn begin_array_value<W: ?Sized + Write>(&mut self, w: &mut W, first: bool) -> io::Result<()> {
        if first { Ok(()) } else { w.write_all(b", ") }
    }
    fn begin_object_key<W: ?Sized + Write>(&mut self, w: &mut W, first: bool) -> io::Result<()> {
        if first { Ok(()) } else { w.write_all(b", ") }
    }
    fn begin_object_value<W: ?Sized + Write>(&mut self, w: &mut W) -> io::Result<()> {
        w.write_all(b": ")
    }
    fn write_bool<W: ?Sized + Write>(&mut self, w: &mut W, value: bool) -> io::Result<()> {
        w.write_all(if value { b"TRUE" } else { b"FALSE" })
    }
}

/// A sink that fails after a fixed number of bytes, like a full disk.
struct Limited {
    left: usize,
}

impl Write for Limited {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if buf.len() > self.left {
            return Err(io::Error::new(io::ErrorKind::StorageFull, "disk full"));
        }
        self.left -= buf.len();
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let events = vec![
        Event { id: 1, kind: "start".into(), data: vec![] },
        Event { id: 2, kind: "sample \"q\"\u{1}".into(), data: vec![0.5, 1.0, 1e10] },
    ];
    let mut out = Vec::new();
    for e in &events {
        serde_json::to_writer(&mut out, e)?;
        out.push(b'\n');
    }
    print!("{}", String::from_utf8_lossy(&out));

    let mut tabbed = Serializer::with_formatter(Vec::new(), PrettyFormatter::with_indent(b"\t"));
    events.serialize(&mut tabbed)?;
    println!("{}", String::from_utf8(tabbed.into_inner())?.replace('\t', "--->"));

    let mut spaced = Serializer::with_formatter(io::stdout(), SpacedFormatter);
    (&events[1], true, Some(false), ()).serialize(&mut spaced)?;
    println!();

    let mut buf = Vec::new();
    let mut ser = Serializer::with_formatter(&mut buf, CompactFormatter);
    let mut seq = ser.serialize_seq(None)?;
    for n in (1..=5).map(|n| n * n) {
        seq.serialize_element(&n)?;
    }
    SerializeSeq::end(seq)?;
    let mut map = ser.serialize_map(Some(1))?;
    map.serialize_entry("total", &55)?;
    SerializeMap::end(map)?;
    println!("{}", std::str::from_utf8(&buf)?);

    let reader = BufReader::with_capacity(8, Cursor::new(&out));
    for event in Deserializer::from_reader(reader).into_iter::<Event>() {
        println!("read {:?}", event?);
    }

    let text = r#"{"a":1} [2,3]  "four" 5 null tru"#;
    let mut stream = Deserializer::from_str(text).into_iter::<Value>();
    while let Some(item) = stream.next() {
        match item {
            Ok(v) => println!("value {v} ends at byte {}", stream.byte_offset()),
            Err(e) => {
                println!("stopped: {e} (eof: {})", e.is_eof());
                break;
            }
        }
    }

    let mut de = Deserializer::from_str("[1, 2] junk");
    println!("{:?}", <(u8, u8)>::deserialize(&mut de)?);
    println!("end: {}", de.end().unwrap_err());

    serde_json::to_writer(Limited { left: 1000 }, &events)?;
    println!("small limit next");
    let err = serde_json::to_writer_pretty(Limited { left: 40 }, &events).unwrap_err();
    println!("is_io={} kind={:?}", err.is_io(), err.io_error_kind());
    Err(Box::new(err))
}
