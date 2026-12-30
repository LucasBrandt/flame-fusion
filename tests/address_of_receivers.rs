use std::cell::{Cell, RefCell, UnsafeCell};
struct S { a: u32, b: [u8; 3] }
impl S { fn at(&self) -> *const u32 { &self.a } fn whole(&mut self) -> *mut S { self } }
fn plus() {
    let mut s = String::from("ab");
    let p = &raw const s;
    s = s + "cd" + &String::from("e");
    println!("{s} {}", unsafe { &*p });
    let q = s.as_ptr();
    s = s + "x";
    println!("{s} {} {}", unsafe { &*p }, q as usize != 0);
}
#[allow(unused_assignments)]
fn cells() {
    let mut c = UnsafeCell::new(42);
    let ptr = c.get();
    c = UnsafeCell::new(13);
    println!("{}", unsafe { ptr.read() });
    let mut d = Cell::new(42);
    let ptr = d.as_ptr();
    d = Cell::new(13);
    println!("{}", unsafe { ptr.read() });
    let mut e = RefCell::new(42);
    let ptr = e.as_ptr();
    e = RefCell::new(13);
    println!("{}", unsafe { *ptr });
    unsafe { *ptr = 14; }
    println!("{e:?} {c:?} {d:?}");
}
#[allow(unused_assignments)]
fn main() {
    cells();
    plus();
    let mut s = S { a: 1, b: [1, 2, 3] };
    let p = s.at();
    s = S { a: 2, b: [4, 5, 6] };
    println!("{} {}", unsafe { *p }, s.b[0]);
    let q = s.whole();
    s = S { a: 3, b: [7, 8, 9] };
    println!("{} {}", unsafe { (*q).a }, unsafe { (*q).b[1] });
    let mut v = vec![1, 2, 3];
    let p = v.as_ptr();
    v = vec![4, 5, 6];
    println!("{}", v.as_ptr() == p);
    let mut a = [1, 2, 3];
    let p = a.as_ptr();
    a = [4, 5, 6];
    println!("{} {}", unsafe { *p.add(1) }, a[0]);
    let p = a.as_mut_ptr();
    a = [7, 8, 9];
    unsafe { *p = 1; }
    println!("{a:?}");
    let mut c = std::sync::atomic::AtomicU8::new(1);
    let p = c.as_ptr();
    c = std::sync::atomic::AtomicU8::new(2);
    println!("{} {c:?}", unsafe { *p });
    let mut c = std::cell::Cell::new(1);
    let p: *mut i32 = c.get_mut();
    c = std::cell::Cell::new(2);
    println!("{} {c:?}", unsafe { *p });
}
