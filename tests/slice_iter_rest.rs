use std::slice; use std::ptr;
struct D(String); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
struct It<'a> { it: slice::Iter<'a, D>, base: *mut D }
impl<'a> Drop for It<'a> { fn drop(&mut self) { let it = std::mem::take(&mut self.it); let n = it.len(); if n == 0 { return; } let p = it.as_slice().as_ptr(); unsafe { let off = p.offset_from(self.base) as usize; println!("{off} {n}"); ptr::drop_in_place(ptr::slice_from_raw_parts_mut(self.base.add(off), n)); } } }
fn main() {
    let mut v: std::mem::ManuallyDrop<Vec<D>> = std::mem::ManuallyDrop::new((0..5).map(|i| D(i.to_string())).collect()); let base = v.as_mut_ptr(); unsafe {
    let mut i = It { it: slice::from_raw_parts(base, 5).iter(), base }; let a = i.it.next().unwrap(); println!("{}", a.0); i.it.next_back(); drop(i);
    let r = &[1u32, 2, 3, 4]; let mut i = r.iter(); i.next(); let s = i.as_slice(); println!("{} {:?}", s.as_ptr() as usize - r.as_ptr() as usize, s);
    let mut w = [1u8, 2, 3]; let b = w.as_ptr() as usize; let mut i = w.iter_mut(); i.next(); println!("{}", i.as_slice().as_ptr() as usize - b); let m = i.into_slice(); m[0] = 9; println!("{:?}", w); }
}
