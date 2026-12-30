// Tagged pointers, addresses in guards, and of an Rc.

mod part_j {
use std::ptr::NonNull; use std::num::NonZero;
pub fn main() {
    let p = NonNull::new(Box::into_raw(Box::new(10u64))).unwrap();
    let a = p.addr(); println!("{} {}", a.get() % 8, a.trailing_zeros() >= 3);
    let q = p.map_addr(|a| unsafe { NonZero::new_unchecked(a.get() | 5) }); println!("{} {}", q.addr().get() & 7, q.addr().get() - a.get());
    let r = q.map_addr(|a| NonZero::new(a.get() & !7).unwrap()); println!("{} {}", unsafe { *r.as_ptr() }, r == p);
    let s = p.with_addr(q.addr()); println!("{}", s == q);
    unsafe { drop(Box::from_raw(r.as_ptr())); }
    let raw = &5u32 as *const u32; let t = raw.map_addr(|a| a | 1); println!("{}", t.addr() - raw.addr()); println!("{}", unsafe { *t.map_addr(|a| a & !1) });
}
}

mod part_k {
trait X { fn addr(self) -> usize; fn add(self, n: usize) -> Self; fn cast(self) -> u8; fn slice(&self) -> u8 { 9 } fn live(&self) -> u8 { 8 } fn owner(&mut self) -> u8 { 7 } }
impl<T> X for std::ptr::NonNull<T> { fn addr(self) -> usize { 1 } fn add(self, _n: usize) -> Self { self } fn cast(self) -> u8 { 3 } }
impl<T> X for *const T { fn addr(self) -> usize { 2 } fn add(self, _n: usize) -> Self { self } fn cast(self) -> u8 { 4 } }
impl X for u8 { fn addr(self) -> usize { 5 } fn add(self, _n: usize) -> Self { self } fn cast(self) -> u8 { self } }
pub fn main() {
    let mut p = std::ptr::NonNull::from(&5); println!("{} {}", X::addr(p), X::cast(p)); println!("{}", unsafe { *p.as_ptr().add(0) }); println!("{}", p.as_ptr().addr() % 4);
    println!("{} {} {}", p.slice(), p.live(), p.owner()); let q = [1u16, 2].as_ptr(); println!("{} {}", unsafe { *q.add(1) }, q.cast::<u8>().is_null()); println!("{} {}", 6u8.cast(), X::cast(q));
}
}

mod part_o {
pub fn main() {
    let mut seen = Vec::new();
    for i in 0..2 {
        let mut s = Some(i); let p; let q;
        match s { Some(ref mut z) if { p = &z as *const _ as usize; q = z as *const i32 as usize; true } => println!("{} {}", p == &z as *const _ as usize, q == z as *const i32 as usize), _ => {} }
        let p; match &s { Some(z) if { p = &z as *const _ as usize; true } => println!("{} {}", p == &z as *const _ as usize, z), _ => {} }
        let p; match s { Some(z) if { p = &z as *const _ as usize; true } => println!("{} {}", p == &z as *const _ as usize, z), _ => {} }
        seen.push(i);
    }
    println!("{}", seen.len());
}
}

mod part_p {
use std::rc::Rc;
pub fn main() {
    let a: Rc<[()]> = Rc::new([(); 3]); let ptr: *const () = Rc::into_raw(a.clone()).cast();
    let b: Rc<[()]> = unsafe { Rc::from_raw(std::ptr::slice_from_raw_parts(ptr, 42)) };
    println!("{} {} {} {}", a == a, a != b, b.len(), Rc::strong_count(&a)); drop(b); println!("{}", Rc::strong_count(&a));
    let c: Rc<[i32]> = Rc::from([1, 2, 3]); let p = Rc::into_raw(c); let d = unsafe { Rc::from_raw(p) }; println!("{d:?} {}", Rc::as_ptr(&d) == p);
}
}

fn main() {
    part_j::main();
    part_k::main();
    part_o::main();
    part_p::main();
}
