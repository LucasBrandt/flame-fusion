use std::mem::{ManuallyDrop, MaybeUninit}; use std::ptr::{NonNull, copy_nonoverlapping}; use std::alloc::*;
union Raw<T, const N: usize> { inline: ManuallyDrop<[MaybeUninit<T>; N]>, heap: NonNull<[MaybeUninit<T>]> }
impl<T, const N: usize> Raw<T, N> {
    fn new() -> Self { Self { inline: ManuallyDrop::new([const { MaybeUninit::uninit() }; N]) } }
    fn from_array<const S: usize>(a: [T; S]) -> Self { let a = ManuallyDrop::new(a); let mut buf = [const { MaybeUninit::<T>::uninit() }; N]; unsafe { copy_nonoverlapping(&raw const a, buf.as_mut_ptr().cast::<ManuallyDrop<[T; S]>>(), 1); } Self { inline: ManuallyDrop::new(buf) } }
    fn pi(&mut self) -> *mut T { (&raw mut self.inline).cast() }
    unsafe fn p(&mut self, h: bool) -> *mut T { if h { self.heap.as_ptr().cast() } else { self.pi() } }
}
struct SV<T, const N: usize> { len: usize, spilled: bool, raw: Raw<T, N> }
impl<T, const N: usize> SV<T, N> {
    fn new() -> Self { SV { len: 0, spilled: false, raw: Raw::new() } }
    fn push(&mut self, x: T) {
        unsafe {
            let cap = if self.spilled { self.raw.heap.len() } else { N };
            if self.len == cap {
                let p = self.raw.p(self.spilled); let l = Layout::array::<T>(cap * 2).unwrap();
                let q: NonNull<T> = Allocator::allocate(&Global, l).unwrap().cast(); copy_nonoverlapping(p, q.as_ptr(), self.len);
                if self.spilled { Global.deallocate(self.raw.heap.cast(), Layout::array::<T>(cap).unwrap()); }
                self.raw.heap = NonNull::slice_from_raw_parts(q.cast(), cap * 2); self.spilled = true;
            }
            self.raw.p(self.spilled).add(self.len).write(x); self.len += 1;
        }
    }
    fn get(&mut self) -> &[T] { unsafe { std::slice::from_raw_parts(self.raw.p(self.spilled), self.len) } }
}
fn main() {
    let mut v: SV<&str, 3> = SV::new(); for s in ["c", "f", "out.tar"] { v.push(s); } println!("{:?}", v.get()); v.push("src"); println!("{:?}", v.get());
    let mut v: SV<String, 2> = SV::new(); for s in ["c", "f", "out.tar", "k", "l"] { v.push(s.to_string()); println!("{:?}", v.get()); }
    let mut v: SV<&str, 3> = SV { len: 2, spilled: false, raw: Raw::from_array(["x", "y"]) }; println!("{:?}", v.get()); v.push("z"); v.push("w"); println!("{:?}", v.get());
    let v: Vec<&str> = "a b".split(' ').collect(); let mut w: SV<&str, 2> = SV::new(); for x in &v { w.push(x); } w.push("t"); println!("{:?}", w.get());
    let mut v: SV<u8, 3> = SV { len: 2, spilled: false, raw: Raw::from_array([7, 8]) }; v.push(9); v.push(10); println!("{:?}", v.get());
}
