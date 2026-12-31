use std::hash::{Hash, Hasher, DefaultHasher, BuildHasher, RandomState};
use std::io::{Read, Write, BufRead, Cursor, Seek, SeekFrom};
use std::fmt::Write as W;
#[derive(Hash)] struct S(u8, String);
struct Mine(u64); impl Hasher for Mine { fn finish(&self) -> u64 { self.0 } fn write(&mut self, b: &[u8]) { for x in b { self.0 = self.0.wrapping_mul(31) + *x as u64; } } }
fn feed<H: Hasher>(h: &mut H) { 7u8.hash(h); S(1, "s".into()).hash(h); h.write_u8(3); [1u8, 2].hash(h); u16::hash_slice(&[1, 2], h); "x".hash(h); (1u8, 'c').hash(h); vec![1u32].hash(h); Some(3i64).hash(h); }
fn out<T: Write>(w: &mut T) { w.write_all(b"ab").unwrap(); write!(w, "{}", 5).unwrap(); w.by_ref().write(b"c").unwrap(); w.flush().unwrap(); }
fn inn<T: Read>(r: &mut T) -> String { let mut b = [0; 2]; r.read_exact(&mut b).unwrap(); let mut s = String::new(); r.by_ref().take(3).read_to_string(&mut s).unwrap(); let mut v = vec![]; r.read_to_end(&mut v).unwrap(); format!("{:?} {} {:?}", b, s, v) }
fn lines<T: BufRead>(r: &mut T) -> Vec<String> { let mut s = String::new(); r.read_line(&mut s).unwrap(); let mut l: Vec<_> = r.lines().map(|x| x.unwrap()).collect(); l.push(s); l }
fn uf<T: Read>(r: &mut T) { Read::by_ref(r).read(&mut [0]).unwrap(); T::by_ref(r).read(&mut [0]).unwrap(); <T as Read>::by_ref(r).read(&mut [0]).unwrap(); println!("{:?}", inn(r)); }
fn it<I: Iterator<Item = u8>>(i: &mut I) -> u32 { let a = i.next(); let b: Vec<u8> = i.by_ref().take(2).collect(); let s: u32 = i.map(|x| x as u32).sum(); println!("{:?} {:?}", a, b); s }
fn main() {
    {let mut h = Box::new(DefaultHasher::new()) as Box<dyn Hasher>; 5u32.hash(&mut h); feed(&mut h); Hash::hash(&7u8, &mut h); <u8 as Hash>::hash_slice(&[7], &mut h); S(2, "t".into()).hash(&mut h); println!("{}", h.finish()); }
    {let mut h: Box<dyn Hasher> = Box::new(Mine(1)); 5u32.hash(&mut h); feed(&mut h); Hash::hash(&7u8, &mut h); <u8 as Hash>::hash_slice(&[7], &mut h); S(2, "t".into()).hash(&mut h); println!("{}", h.finish()); { let r = &mut h; 5u8.hash(r); Hash::hash(&7u8, r); <u8 as Hash>::hash(&7, r); <u8 as Hash>::hash_slice(&[7], r); Hash::hash_slice(&[7u16], r); 1.5f64.to_bits().hash(r); Hash::hash(&5u8, r); r.write(&[1]); } println!("{}", h.finish()); h = Box::new(Mine(2)); println!("{}", h.finish()); }
    {let mut w: Box<dyn Write> = Box::new(Vec::new()); out(&mut w); std::io::copy(&mut &b"xyz"[..], &mut w).unwrap(); let mut w: Box<dyn Write> = Box::new(std::io::stdout()); out(&mut w); println!(); writeln!(&mut w, "q").unwrap(); std::io::copy(&mut &b"xyz\n"[..], &mut w).unwrap(); }
    {uf(&mut (Box::new(Cursor::new(b"abcdefghijklm".to_vec())) as Box<dyn Read>)); uf(&mut Cursor::new(b"abcdefghijklm".to_vec())); let mut r: Box<dyn Read> = Box::new(Cursor::new(b"abcdefgh".to_vec())); println!("{}", inn(&mut r)); let mut r: Box<dyn Read> = Box::new(&b"abc"[..]); println!("{}", std::io::copy(&mut r, &mut std::io::stdout()).unwrap()); println!("{}", std::io::read_to_string(&mut r).unwrap()); }
    {let mut b: Box<dyn BufRead> = Box::new(Cursor::new("a\nb\nc")); println!("{:?}", lines(&mut b)); }
    {let mut b: Box<dyn Iterator<Item = u8>> = Box::new(vec![1, 2, 3, 4, 5].into_iter()); println!("{}", it(&mut b)); println!("{:?}", (&mut b).next()); }
    {let mut b: Box<dyn Iterator<Item = u8>> = Box::new(0..9); let mut z = (&mut b).zip(0..2); println!("{:?} {:?}", z.next(), z.next()); let mut t = Vec::new(); t.extend(&mut b); println!("{:?}", t); let mut b: Box<dyn Iterator<Item = u8>> = Box::new(0..9); for x in &mut b { if x > 3 { break; } } println!("{:?} {}", b.next(), Vec::from_iter(&mut b).len()); println!("{:?}", b.max()); }
    {let mut f: Box<dyn W> = Box::new(String::new()); write!(&mut f, "{}", 1).unwrap(); write!(f, "{}", 1).unwrap(); f.write_str("x").unwrap(); { let g = &mut f; g.write_char('c').unwrap(); std::fmt::write(&mut **g, format_args!("{}", 2)).unwrap(); write!(g, "3").unwrap(); } }
    {let mut c: Box<dyn FnMut(u8) -> u8> = { let mut n = 0; Box::new(move |x| { n += x; n }) }; println!("{:?}", [1u8, 2, 3].map(&mut c)); println!("{:?} {}", (0..3).map(&mut c).collect::<Vec<_>>(), c(1)); let d = &mut c; println!("{} {}", d(1), (*d)(2)); println!("{:?}", Some(1).map(d)); }
    {trait RS: Read + Seek {} impl<T: Read + Seek> RS for T {} let mut s: Box<dyn RS> = Box::new(Cursor::new(vec![1u8, 2, 3])); fn sk<T: Seek + ?Sized>(t: &mut T) -> u64 { t.seek(SeekFrom::End(-1)).unwrap() } println!("{} {:?}", sk(&mut *s), { let mut v = vec![]; s.read_to_end(&mut v).unwrap(); v }); }
}
