use std::io::{self, *};
trait RS: Read + Seek {} impl<T: Read + Seek> RS for T {}
trait BW: BufRead + Write {}
struct Slow(Vec<u8>, usize);
impl Read for Slow { fn read(&mut self, b: &mut [u8]) -> io::Result<usize> { let n = (self.0.len() - self.1).min(b.len()).min(2); b[..n].copy_from_slice(&self.0[self.1..self.1 + n]); self.1 += n; Ok(n) } }
struct Up(Vec<u8>); impl Write for Up { fn write(&mut self, b: &[u8]) -> io::Result<usize> { let n = b.len().min(3); self.0.extend(b[..n].iter().map(|x| x.to_ascii_uppercase())); println!("w{}", n); Ok(n) } fn flush(&mut self) -> io::Result<()> { println!("flush {:?}", String::from_utf8_lossy(&self.0)); Ok(()) } }
fn src(k: usize) -> Box<dyn Read> { let t = b"ab\ncd\nefghijklmnop".to_vec(); match k { 0 => Box::new(Cursor::new(t)), 1 => Box::new(Slow(t, 0)), 2 => Box::new(io::empty()), 3 => Box::new(io::repeat(b'z').take(12)), _ => Box::new(&b"static\ntext, a bit longer"[..]) } }
fn all<T: Read>(r: &mut T, o: T) {
    let mut b = [0; 1]; println!("{:?}", r.read(&mut b).map(|n| (n, b)).ok());
    let mut s = String::new(); r.take(2).read_to_string(&mut s).unwrap(); println!("{:?}", s); println!("{:?}", r.by_ref().bytes().take(2).map(|x| x.unwrap()).collect::<Vec<_>>());
    s.clear(); r.by_ref().chain(&b"++"[..]).take(5).read_to_string(&mut s).unwrap(); println!("{:?}", s);
    { let mut br = BufReader::with_capacity(4, &mut *r); s.clear(); println!("{:?} {:?}", br.read_line(&mut s).unwrap(), s); br.get_mut().read(&mut b).unwrap(); println!("{:?} {:?}", b, br.buffer()); }
    *r = o; let mut v = Vec::new(); r.read_to_end(&mut v).unwrap(); println!("{}", v.len()); println!("{:?}", io::copy(r, &mut io::sink()).unwrap());
}
fn put<W: Write>(w: &mut W, o: W) { w.write_all(b"hello").unwrap(); write!(w, "{}-{}", 1, 2).unwrap(); { let mut b = BufWriter::with_capacity(4, &mut *w); b.write_all(b"xy").unwrap(); writeln!(b, "z").unwrap(); b.get_mut().write(b"!").unwrap(); } w.by_ref().by_ref().flush().unwrap(); { let mut l = LineWriter::new(w.by_ref()); l.write_all(b"q\nr").unwrap(); } *w = o; w.write_all(b"new").unwrap(); w.flush().unwrap(); io::copy(&mut &b"cop"[..], w).unwrap(); w.flush().unwrap(); }
fn main() {
    for k in 0..5 { println!("-- {}", k); let mut r = src(k); all(&mut r, src(4 - k)); let mut r = src(k); { let q = &mut r; let mut x = q.take(3); let mut s = String::new(); x.read_to_string(&mut s).unwrap(); println!("{:?} {}", s, x.limit()); **x.get_mut() = src(1); x.set_limit(2); s.clear(); x.read_to_string(&mut s).unwrap(); println!("{:?}", s); } println!("{}", io::read_to_string(&mut r).unwrap()); println!("{}", BufReader::new(src(k)).lines().map(|l| l.unwrap()).collect::<Vec<_>>().join("|")); }
    all(&mut Slow(vec![1, 2, 3], 0), Slow(vec![4; 9], 1));
    let mut w: Box<dyn Write> = Box::new(Up(vec![])); put(&mut w, Box::new(Up(vec![1]))); let mut w: Box<dyn Write> = Box::new(io::sink()); put(&mut w, Box::new(Up(vec![]))); put(&mut Up(vec![]), Up(vec![]));
    let mut s: Box<dyn RS> = Box::new(Cursor::new(b"0123456789".to_vec())); s.seek(SeekFrom::Start(3)).unwrap(); let mut v = String::new(); (&mut s).take(2).read_to_string(&mut v).unwrap(); println!("{} {}", v, s.stream_position().unwrap()); s.rewind().unwrap(); let mut b = BufReader::new(&mut *s); b.seek(SeekFrom::Current(4)).unwrap(); v.clear(); b.read_to_string(&mut v).unwrap(); println!("{}", v);
    let mut b: Box<dyn BufRead> = Box::new(BufReader::new(src(0))); { let q = &mut b; println!("{:?}", q.lines().next().unwrap().unwrap()); } println!("{:?}", b.by_ref().split(b'\n').map(|x| x.unwrap().len()).collect::<Vec<_>>()); println!("{:?}", b.fill_buf().unwrap()); b = Box::new(Cursor::new("l1\nl2")); let mut v = vec![]; b.read_until(b'1', &mut v).unwrap(); println!("{:?} {:?}", v, (&mut b).lines().collect::<io::Result<Vec<_>>>());
}
