use std::alloc::{alloc, Layout}; use std::ptr::NonNull;
#[derive(Copy, Clone, PartialEq, Debug)] #[repr(transparent)] struct Tag(u8);
trait Fill { fn fill_tag(&mut self, t: Tag); } impl Fill for [Tag] { fn fill_tag(&mut self, t: Tag) { let n = self.len(); unsafe { self.as_mut_ptr().write_bytes(t.0, n) } } }
struct Raw { ctrl: NonNull<u8>, n: usize } impl Raw { fn slice(&mut self) -> &mut [Tag] { unsafe { std::slice::from_raw_parts_mut(self.ctrl.as_ptr().cast(), self.n) } } fn group(&self, i: usize) -> u64 { unsafe { (self.ctrl.as_ptr().add(i) as *const u64).read_unaligned() } } }
fn main() { let n = 16; let p = unsafe { alloc(Layout::from_size_align(16 + n, 16).unwrap()) }; let mut r = Raw { ctrl: unsafe { NonNull::new_unchecked(p.add(16)) }, n };
 r.slice().fill_tag(Tag(0xff)); println!("{:x} {:x}", r.group(0), r.group(8)); r.slice()[3] = Tag(1); println!("{:x}", r.group(0)); r.slice().fill(Tag(0x80)); println!("{:x}", r.group(4)); unsafe { *r.ctrl.as_ptr().add(9) = 7; } println!("{:?}", r.slice()[9]); println!("{}", r.slice().len());
 for t in r.slice().iter_mut() { *t = Tag(t.0 >> 1); } println!("{:x}", r.group(8)); r.slice()[..4].copy_from_slice(&[Tag(1), Tag(2), Tag(3), Tag(4)]); println!("{:x}", r.group(0)); }
