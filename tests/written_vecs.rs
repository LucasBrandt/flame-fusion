// A Vec that is only ever written to holds bytes.
use std::io::{self, Write};
fn genr(mut w: impl Write) -> io::Result<()> { w.write_all(b"g\n")?; w.by_ref().flush() }
fn gr(w: &mut impl Write) -> io::Result<()> { writeln!(w, "x") }
fn gd(w: &mut dyn Write) -> io::Result<()> { writeln!(w, "x") }
fn main() { let mut v = Vec::new(); genr(&mut v).unwrap(); println!("{v:?}"); let mut v = Vec::new(); gr(&mut v).unwrap(); println!("{v:?}"); let mut v = Vec::new(); gd(&mut v).unwrap(); println!("{v:?}"); let mut v = Vec::new(); genr(io::BufWriter::new(&mut v)).unwrap(); println!("{v:?}"); }
