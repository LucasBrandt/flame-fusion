// Vectored writes through LineWriter and BufWriter, copies in one piece, clone_into that keeps its room.
use std::io::*; use std::borrow::Cow; use std::path::*;
struct O(usize); impl Write for O { fn write(&mut self, b: &[u8]) -> Result<usize> { self.0 = self.0.max(b.len()); Ok(b.len()) } fn flush(&mut self) -> Result<()> { Ok(()) } }
#[derive(Clone, Copy, PartialEq, Debug)] struct U(i32);
fn main() {
    let mut a = LineWriter::new(Vec::new());
    println!("{:?} {:?}", a.write_vectored(&[IoSlice::new(&[]), IoSlice::new(b"\n"), IoSlice::new(&[]), IoSlice::new(b"a")]), a.get_ref());
    println!("{:?} {:?}", a.write_vectored(&[IoSlice::new(&[]), IoSlice::new(b"b"), IoSlice::new(&[]), IoSlice::new(b"a"), IoSlice::new(&[]), IoSlice::new(b"c")]), a.get_ref());
    a.flush().unwrap(); println!("{:?}", a.get_ref());
    println!("{:?} {:?}", a.write_vectored(&[]), a.write_vectored(&[IoSlice::new(&[]), IoSlice::new(&[])])); println!("{:?} {:?}", a.write_vectored(&[IoSlice::new(b"a\nb")]), a.get_ref());
    let mut s = [1u8; 60 * 1024].as_slice(); let mut k = O(0); println!("{:?} {}", copy(&mut s, &mut k), k.0);
    let mut d = std::collections::VecDeque::from(vec![1u8; 30000]); let mut k = O(0); println!("{:?} {} {}", copy(&mut d, &mut k), k.0, d.len());
    let mut r = BufReader::with_capacity(4, Cursor::new(vec![5u8, 6, 7, 0, 1, 2, 3, 4])); let mut b = [0, 0]; r.read_exact(&mut b).unwrap(); println!("{:?}", r.stream_position()); r.get_mut().seek(SeekFrom::Start(0)).unwrap();
    println!("{}", std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| r.stream_position().ok())).is_err());
    let mut c: Cow<str> = Cow::Owned(String::with_capacity(25)); let o: Cow<str> = Cow::Owned("hi".to_string()); c.clone_from(&o); println!("{}", c); println!("{}", c.into_owned().capacity() >= 25);
    let mut p = PathBuf::from("supercalifragilistic"); Path::new("short").clone_into(&mut p); println!("{:?}", p); println!("{}", p.into_os_string().capacity() >= 15);
    let v = String::from("x"); let a: &[String; 1] = std::array::from_ref(&v); println!("{:?} {}", a, std::ptr::eq(&a[0], &v)); let q = std::slice::from_ref(&v); println!("{}", std::ptr::eq(&q[0], &v));
    let v: &[U] = &[U(1), U(2)]; let p: [*const U; 2] = match v { [a, b] => [a as *const _, b as *const _], _ => unreachable!() }; println!("{} {}", &v[1] as *const _ == p[1], v.iter().nth(1).unwrap() as *const _ == p[1]);
}
