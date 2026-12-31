use std::io::{self, *};
use std::fs::File;
fn go(mut r: Box<dyn Read>, w: &mut dyn Write) { println!("{:?}", io::copy(&mut r, w)); }
struct Up<W: Write>(W); impl<W: Write> Write for Up<W> { fn write(&mut self, b: &[u8]) -> io::Result<usize> { self.0.write_all(&b.to_ascii_uppercase())?; Ok(b.len()) } fn flush(&mut self) -> io::Result<()> { self.0.flush() } }
fn main() {
  let dir = std::env::temp_dir().join(format!("flame-fusion-copies-{}", std::process::id())); std::fs::create_dir_all(&dir).unwrap(); std::env::set_current_dir(&dir).unwrap();
  let mut v = Vec::new(); go(Box::new(&b"hello"[..]), &mut v); go(Box::new(BufReader::new(&b"hello"[..])), &mut v); println!("{v:?}");
  { let mut f = File::create("x").unwrap(); io::copy(&mut "some text\n".as_bytes(), &mut f).unwrap(); io::copy(&mut io::repeat(65).take(20000), &mut BufWriter::new(&mut f)).unwrap(); }
  let mut u = Up(Vec::new()); println!("{:?}", io::copy(&mut File::open("x").unwrap(), &mut u)); println!("{}", u.0.len());
  println!("{:?}", io::copy(&mut BufReader::new(File::open("x").unwrap()), &mut io::sink())); println!("{:?}", io::copy(&mut io::empty(), &mut io::stdout()));
  let mut s = BufReader::new(File::open("x").unwrap()); let mut l = String::new(); s.read_line(&mut l).unwrap(); let mut out = Vec::new(); println!("{:?}", io::copy(&mut s.by_ref().take(9), &mut out)); println!("{out:?}");
  println!("{:?}", io::copy(&mut Cursor::new("abc\n"), &mut Up(io::stdout().lock())));
  println!("{:?}", io::repeat(1).read_to_end(&mut vec![]));
  std::fs::remove_dir_all(&dir).unwrap();
}
