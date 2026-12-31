use std::cell::UnsafeCell;
struct S { n: u32, m: u16, l: [u16; 3] }
impl S { fn at(&self) -> usize { self as *const S as usize } fn m(&self) -> *const u16 { &self.m } fn l(&self) -> usize { self.l.as_ptr() as usize } }
struct W { a: u8, s: S }
fn s(n: u32) -> S { S { n, m: 1, l: [1; 3] } }
fn main() {
    let v = vec![s(1), s(2)];
    let b = v.as_ptr() as usize;
    println!("{} {} {}", v[1].at().wrapping_sub(b), (v[1].m() as usize).wrapping_sub(b), v[1].l().wrapping_sub(b));
    let w = W { a: 1, s: s(3) };
    let b = &raw const w as usize;
    println!("{} {} {}", w.s.at().wrapping_sub(b), (w.s.m() as usize).wrapping_sub(b), w.s.l().wrapping_sub(b));
    let u = UnsafeCell::new([s(1), s(2)]);
    let b = u.get();
    let r = unsafe { &*b };
    println!("{} {}", (r as *const [S; 2] as usize).wrapping_sub(b as usize), (&raw const r[1].n as usize).wrapping_sub(b as usize));
    println!("{} {}", r[1].at().wrapping_sub(b as usize), r[1].l().wrapping_sub(b as usize));
    println!("{} {}", w.a, w.s.n + r[0].n);
}
