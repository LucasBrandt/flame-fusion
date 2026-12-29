// Writing beyond the end of a Vec, by way of slices made from its pointer.
use std::mem::{ManuallyDrop, MaybeUninit}; use std::slice;
struct Buf { p: *mut u8, len: usize, cap: usize }
impl Buf { fn new(n: usize) -> Buf { let mut v = ManuallyDrop::new(Vec::<u8>::with_capacity(n)); Buf { p: v.as_mut_ptr(), len: 0, cap: v.capacity() } } fn put(&mut self, s: &[u8]) { unsafe { let d = slice::from_raw_parts_mut(self.p.add(self.len) as *mut MaybeUninit<u8>, self.cap - self.len); for (a, b) in d.iter_mut().zip(s) { a.write(*b); } } self.len += s.len(); } fn put2(&mut self, s: &[u8]) { unsafe { slice::from_raw_parts_mut(self.p.add(self.len), s.len()).copy_from_slice(s); } self.len += s.len(); } fn get(&self) -> &[u8] { unsafe { slice::from_raw_parts(self.p, self.len) } } }
impl Drop for Buf { fn drop(&mut self) { unsafe { drop(Vec::from_raw_parts(self.p, self.len, self.cap)) } } }
fn main() {
    let mut b = Buf::new(16); println!("{:?}", b.get()); b.put(b"hello"); println!("{:?} {}", b.get(), std::str::from_utf8(b.get()).unwrap()); b.put2(b", you"); println!("{} {:?}", String::from_utf8_lossy(b.get()), &b.get()[3..7]); println!("{:?} {:?} {}", b.get().first(), b.get().iter().rev().next(), b.get().contains(&b'y')); let mut v = b.get().to_vec(); v.sort(); println!("{:?} {}", v, b.get() == &v[..]);
    let mut v: Vec<u16> = Vec::with_capacity(4); v.push(1); unsafe { let s = slice::from_raw_parts_mut(v.as_mut_ptr(), 3); s[1] = 7; s[2] = 9; v.set_len(3); } println!("{:?}", v); let sp = v.spare_capacity_mut(); println!("{}", sp.len()); sp[0].write(4); unsafe { v.set_len(4); } println!("{:?}", v);
}
