// Blocks laid over what may not have been written yet, and over the numbers they are made of.
use std::{mem::MaybeUninit, ptr::NonNull, mem::ManuallyDrop, ops::BitXorAssign};
#[derive(Copy, Clone, PartialEq, Debug)] #[repr(transparent)] struct B(usize);
impl BitXorAssign for B { fn bitxor_assign(&mut self, o: Self) { self.0 ^= o.0 } }
struct S { data: NonNull<MaybeUninit<B>>, cap: usize, len: usize }
impl S {
    fn from(v: Vec<B>) -> S { let mut v = ManuallyDrop::new(v); S { data: NonNull::new(v.as_mut_ptr().cast()).unwrap(), cap: v.capacity(), len: v.len() } }
    fn blocks(&self) -> &[B] { unsafe { std::slice::from_raw_parts(self.data.as_ptr().cast(), self.len) } }
    fn blocks_mut(&mut self) -> &mut [B] { unsafe { std::slice::from_raw_parts_mut(self.data.as_ptr().cast(), self.len) } }
    fn words(&mut self) -> &mut [usize] { unsafe { std::slice::from_raw_parts_mut(self.data.as_ptr().cast(), self.len) } }
    fn grow(&mut self, n: usize) { let mut v: Vec<MaybeUninit<B>> = unsafe { Vec::from_raw_parts(self.data.as_ptr(), self.len, self.cap) }; v.resize(n, MaybeUninit::new(B(0))); let mut v = ManuallyDrop::new(v); self.data = NonNull::new(v.as_mut_ptr()).unwrap(); self.cap = v.capacity(); self.len = n; }
}
impl Drop for S { fn drop(&mut self) { drop(unsafe { Vec::from_raw_parts(self.data.as_ptr(), self.len, self.cap) }) } }
fn main() {
    let mut a = S::from(vec![B(1), B(2)]); let b = S::from(vec![B(3), B(3), B(8)]);
    a.words()[1] = 6; for w in a.words().iter_mut() { *w |= 16; }
    a.blocks_mut().iter_mut().zip(b.blocks()).for_each(|(x, y)| *x ^= *y); println!("{:?}", a.blocks());
    a.grow(3); println!("{:?}", a.blocks());
    a.words()[2] |= 1; a.blocks_mut().iter_mut().zip(b.blocks().iter()).for_each(|(x, y)| *x ^= *y); println!("{:?}", a.blocks());
    for x in a.blocks_mut() { *x ^= B(1); } a.blocks_mut()[0] ^= B(128); println!("{:?}", a.blocks()); println!("{:?}", a.words());
}
