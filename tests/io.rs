use std::io::{self, prelude::*, BufReader, Cursor};
fn main() -> io::Result<()> {
    let mut c = Cursor::new(b"hello\nworld\r\nlast".to_vec());
    let mut line = String::new();
    println!("{}", c.read_line(&mut line)?);
    print!("{line}");
    for l in c.lines() { println!("{:?}", l?); }
    let mut out = Vec::new();
    write!(out, "a{}b", 1)?;
    writeln!(&mut out, "z{:?}", "q")?;
    out.write_all(b"xyz")?;
    println!("{:?}", String::from_utf8(out).unwrap());
    let r = BufReader::new(&b"one two\nthree"[..]);
    println!("{:?}", r.lines().map(|l| l.unwrap()).collect::<Vec<_>>());
    let e = io::Error::new(io::ErrorKind::Other, "oh no");
    println!("{:?} {} {:?}", e, e, e.kind());
    Ok(())
}
