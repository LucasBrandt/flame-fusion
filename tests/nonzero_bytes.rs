use std::num::NonZeroU64; use std::ptr::NonNull; use std::mem;
#[repr(C, align(8))] struct Id { head: NonNull<u8>, tail: [u8; 0] }
impl Id { fn empty() -> Self { const H: NonNull<u8> = unsafe { NonNull::new_unchecked(!0 as *mut u8) }; Id { head: H, tail: [] } }
 fn new(s: &str) -> Self { let mut b = [0u8; mem::size_of::<Id>()]; b[..s.len()].copy_from_slice(s.as_bytes()); unsafe { mem::transmute::<[u8; mem::size_of::<Id>()], Id>(b) } }
 fn is_empty(&self) -> bool { let e = Self::empty(); self.head == e.head && self.tail == e.tail }
 fn repr(&self) -> NonZeroU64 { unsafe { mem::transmute_copy(&self.head) } } }
fn main() { let (a, b, e) = (Id::new("ab"), Id::new("abc"), Id::empty()); println!("{} {} {}", a.is_empty(), b.is_empty(), e.is_empty()); println!("{:x} {:x} {:x}", a.repr(), b.repr(), e.repr()); println!("{} {}", a.head == b.head, a.repr() == Id::new("ab").repr()); }
