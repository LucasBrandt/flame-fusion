// A Vec and a Box with an allocator: compared with slices, cloned as a slice, as large as std's.
use std::alloc::*; use std::ptr::NonNull; use std::mem::size_of as s;
#[derive(Clone)] struct Say(u8); unsafe impl Allocator for Say { fn allocate(&self, l: Layout) -> Result<NonNull<[u8]>, AllocError> { println!("allocate {}", l.size()); Global.allocate(l) } unsafe fn deallocate(&self, p: NonNull<u8>, l: Layout) { println!("free {}", l.size()); unsafe { Global.deallocate(p, l) } } }
fn sum(v: &[u8]) -> u32 { v.iter().map(|x| *x as u32).sum() }
fn main() { slices(); clones(); sizes(); }
fn slices() {
    let mut v = Vec::with_capacity_in(3, Say(1)); v.push(1u8); v.push(2); v.push(9);
    v[1] = 7; println!("{} {} {:?}", v[1], v.len(), &v[1..]);
    println!("{}", sum(&v));
    v.reverse(); println!("{:?} {}", v, v == [9, 7, 1]);
    println!("{}", v[1..] == [7, 1]);
    for x in v.iter_mut() { *x += 1; }
    println!("{:?} {}", v.as_slice(), v.contains(&8));
    let p = v.as_ptr() as usize; println!("{}", p % 2 == v.as_ptr() as usize % 2);
}
fn clones() { let mut v = Vec::with_capacity_in(3, Say(2)); v.push(1u8); v.push(5); let b = v.into_boxed_slice(); let c = b.clone(); println!("{:?} {} {}", c, b == c, b.len()); let mut d = b.clone(); d[0] = 9; d.clone_from(&b); println!("{:?} {:?}", d, d.cmp(&c)); }
fn sizes() { let mut v = Vec::with_capacity_in(3, Say(1)); v.push(1u8);
println!("{} {} {} {} {}", s::<Vec<u8, Say>>(), s::<Option<Vec<u8, Say>>>(), s::<Option<Option<Vec<u8, Say>>>>(), s::<Box<u8, Say>>(), s::<Option<Box<[u8], Say>>>()); }
