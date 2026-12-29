fn s1<F: Copy>(_: F) -> usize { size_of::<F>() }
fn s2<F: Fn()>(_: F) -> usize { size_of::<F>() }
fn s3<F>(_: F) -> usize where F: Fn() { size_of::<F>() }
fn sizes() {
    println!("{} {} {}", s1(a), s2(a), s3(a));
    println!("{} {} {}", s1(a as fn()), s2(a as fn()), s3(a as fn()));
}
use std::mem::{size_of, zeroed, transmute_copy};
fn a() { println!("a"); }
fn b() { println!("b"); }
fn g<T: std::fmt::Debug + Default>() { println!("{:?}", T::default()); }
fn conjure<F: Fn() + Copy>(_: F) -> fn() {
    fn call<F: Fn()>() { let f: F = unsafe { transmute_copy::<(), F>(&()) }; f() }
    assert_eq!(size_of::<F>(), 0);
    call::<F>
}
fn main() {
    sizes();
    assert_eq!(!0usize as *const (), -1i8 as *const ());
    conjure(a)(); conjure(b)(); conjure(g::<i32>)(); conjure(g::<String>)();
    let p: *const u8 = std::ptr::null(); let q = p;
    let v = vec![(p, 1.5)]; let w = vec![(q, 1.5)];
    println!("{} {}", v == w, p != q);
    println!("{:?}", v.partial_cmp(&w));
    let x = [1u8, 2]; let r = [&x[0] as *const u8, &x[1] as *const u8];
    println!("{} {} {}", r[0] < r[1], &r[0] == &r[1], r[0] == &x[0] as *const u8);
}
