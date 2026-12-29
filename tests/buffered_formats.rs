use std::fmt;
use std::io::{self, BufWriter, LineWriter, Write};
struct Slow(Vec<u8>, usize);
impl Write for Slow {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> { let n = b.len().min(self.1); self.0.extend_from_slice(&b[..n]); println!("write {:?} -> {n}", String::from_utf8_lossy(&b[..n.min(9)])); Ok(n) }
    fn flush(&mut self) -> io::Result<()> { println!("flush"); Ok(()) }
}
struct P(i32);
impl fmt::Display for P { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("<")?; if self.0 < 0 { return Err(fmt::Error); } write!(f, "{}", self.0)?; f.write_str(">") } }
fn main() -> io::Result<()> {
    let mut o = BufWriter::with_capacity(8, Slow(vec![], 5));
    writeln!(o, "a{}b", P(12))?;
    write!(o, "{:?}{}", "long text", P(3))?;
    write!(o, "{}", "a much longer text than the buffer")?;
    println!("{:?}", o.buffer().len());
    println!("{:?}", write!(o, "x{}", P(1)).is_ok());
    o.flush()?;
    let s = o.into_inner().map_err(|e| e.into_error())?;
    println!("{:?}", String::from_utf8(s.0).unwrap());
    let out = io::stdout();
    let mut o = BufWriter::new(out.lock());
    writeln!(o, "{} {:?}", P(5), Some("x"))?;
    writeln!(o, "{}", char::from_u32(65).unwrap_or('?'))?;
    let mut l = LineWriter::new(Slow(vec![], 100));
    write!(l, "one\ntwo{}", P(7))?;
    write!(l, "\nthree")?;
    l.flush()?;
    let mut v = [0u8; 6];
    println!("{:?} {:?}", write!(&mut v[..], "ab{}", P(1)), write!(&mut v[..], "abcdefgh{}", 1).map_err(|e| e.kind()));
    println!("{:?}", v);
    Ok(())
}
