// exit: 101
// Line by line, buffer by buffer.
use std::io::{self, *};
use std::fmt;
struct P(u8);
impl fmt::Display for P { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("ab")?; if self.0 == 0 { panic!("in fmt") }; println!("inner {}", self.0); eprintln!("einner"); f.write_str("cd") } }
#[derive(Debug)] struct L(Vec<String>);
impl Write for L { fn write(&mut self, b: &[u8]) -> io::Result<usize> { self.0.push(String::from_utf8_lossy(b).into_owned()); Ok(b.len()) } fn flush(&mut self) -> io::Result<()> { self.0.push("FL".into()); Ok(()) } }
#[derive(Debug)] struct E(i32);
impl Write for E { fn write(&mut self, b: &[u8]) -> io::Result<usize> { self.0 -= 1; if self.0 < 0 { Err(io::Error::new(ErrorKind::Other, "full")) } else { Ok(1) } } fn flush(&mut self) -> io::Result<()> { Ok(()) } }
#[derive(Debug)] struct Rd(Vec<io::Result<Vec<u8>>>);
impl Read for Rd { fn read(&mut self, b: &mut [u8]) -> io::Result<usize> { if self.0.is_empty() { return Ok(0) } let x = self.0.remove(0)?; b[..x.len()].copy_from_slice(&x); Ok(x.len()) } }
fn main() {
    println!("a {} b", P(1));
    print!("a {} b", P(2));
    println!();
    eprintln!("a {} b", P(3));
    let mut l = LineWriter::new(L(vec![]));
    write!(l, "ab{}c\nde", 5).unwrap(); println!("{:?}", l.get_ref().0);
    l.write_all(b"xyz\nq\nr").unwrap(); println!("{:?}", l.get_ref().0);
    println!("{:?}", l.write(b"u\n\n")); println!("{:?}", l);
    l.flush().unwrap(); println!("{:?}", l.get_ref().0);
    let mut l = BufWriter::with_capacity(4, L(vec![]));
    write!(l, "ab{}c\nde", 5).unwrap(); write!(l, "{:>5}{:?}", 5, "xx").unwrap(); println!("{:?}", l.get_ref().0);
    println!("{:?}", l.buffer());
    let mut l = L(vec![]); write!(l, "ab{}c{:>4}{:?}{:.2}", 5, 6, "q\n", 1.0).unwrap(); println!("{:?}", l.0);
    let mut l = L(vec![]); writeln!(l, "{:#?}", (1, "a")).unwrap(); println!("{:?}", l.0);
    let mut e = E(3); println!("{:?} {}", write!(e, "abcdef"), e.0);
    let mut e = BufWriter::with_capacity(4, E(3)); println!("{:?}", e.write_all(b"abcd")); println!("{:?}", e.write_all(b"ef")); println!("{:?}", e.buffer());
    println!("{:?}", e.flush()); 
    match e.into_inner() { Err(x) => { println!("{} {:?} ", x, x.error()); let (e, w) = x.into_parts(); println!("{:?} {:?}", e, w.into_parts().1) } Ok(_) => println!("ok") }
    let mut r = Rd(vec![Ok(vec![b'a', b'b']), Err(ErrorKind::Interrupted.into()), Ok(vec![b'c']), Err(io::Error::other("x")), Ok(vec![b'd'])]);
    let mut s = String::new(); println!("{:?} {:?}", r.read_to_string(&mut s), s); println!("{:?} {:?}", r.read_to_string(&mut s), s);
    let mut r = BufReader::new(Rd(vec![Ok(b"ab\nc".to_vec()), Err(ErrorKind::Interrupted.into()), Ok(vec![b'c']), Err(io::Error::other("x")), Ok(b"d\r\n\r\ne\r".to_vec())]));
    for l in r.by_ref().lines() { println!("{:?}", l); }
    let mut r = BufReader::new(Rd(vec![Ok(b"ab,c".to_vec()), Err(io::Error::other("x")), Ok(b"d,,".to_vec())]));
    for l in r.by_ref().split(b',') { println!("{:?}", l); }
    let r = Rd(vec![Ok(b"a".to_vec())]).chain(&b"cd"[..]); println!("{:?}", r.bytes().map(|x| x.unwrap()).collect::<Vec<_>>());
    let mut t = (&b"hello world"[..]).take(5); let mut b = [0; 3]; t.read(&mut b).unwrap(); println!("{:?} {}", t, t.limit()); t.set_limit(100); let mut s = String::new(); t.read_to_string(&mut s).unwrap(); println!("{s}");
    let mut br = BufReader::with_capacity(3, Cursor::new(b"0123456789".to_vec())); let mut b = [0; 2]; br.read_exact(&mut b).unwrap(); println!("{:?} {:?}", br.stream_position(), br);
    br.seek_relative(1).unwrap(); println!("{:?} {:?}", br.buffer(), br.get_ref().position()); br.seek_relative(-2).unwrap(); println!("{:?} {:?}", br.buffer(), br.get_ref().position()); println!("{:?}", br.seek(SeekFrom::Current(4))); println!("{:?}", br.fill_buf());
    println!("{:?}", br.seek(SeekFrom::Current(-40)));
    for k in [ErrorKind::NotFound, ErrorKind::Other, ErrorKind::UnexpectedEof] { let e: io::Error = k.into(); println!("{e} {e:?} {:?} {:?}", e.kind(), e.get_ref().is_some()); }
    for c in [1, 2, 13, 17, 20, 21, 22, 28, 32] { let e = io::Error::from_raw_os_error(c); println!("{e:?} {e}"); }
    let e = io::Error::from_raw_os_error(-5); println!("{e:?} {e}");
    let e = io::Error::from_raw_os_error(5000); println!("{e:?} {e}");
    let e = io::Error::new(ErrorKind::InvalidData, io::Error::from_raw_os_error(2)); println!("{e:?} {e} {:?}", std::error::Error::source(&e).map(|s| s.to_string()));
    println!("{:?}", e.downcast::<io::Error>());
    println!("{:#?}", io::Error::from_raw_os_error(2));
    let r = std::panic::catch_unwind(|| println!("z{}w", P(0))); println!("{}", r.is_err());
    print!("no newline {}", P(0));
}
