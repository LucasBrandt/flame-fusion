// Closures that hold nothing, laid over what wraps them and back.
use std::mem::{size_of_val, transmute, transmute_copy};
#[repr(transparent)]
#[derive(Clone, Copy)]
struct Wrapper<T>(T);
#[derive(Clone, Copy)]
struct Zst;
#[repr(transparent)]
struct Deep<T>(Zst, [Wrapper<T>; 1], ());
fn id<T>(x: T) -> T { x }
fn through<T: Clone, U: Clone>(t: T, u: U) -> (T, U) {
    let f: fn(T) -> T = id;
    let g: fn(U) -> U = unsafe { transmute(f) };
    let u = g(u.clone());
    let f: fn(U) -> U = id;
    let g: fn(T) -> T = unsafe { transmute(f) };
    (g(t.clone()), u)
}
fn wrap<F: Fn(i32) -> i32 + Copy>(f: F) {
    let w: Wrapper<F> = unsafe { transmute_copy(&f) };
    println!("{} {}", w.0(1), size_of_val(&w));
    let d: Deep<F> = unsafe { transmute_copy(&w) };
    println!("{}", (d.1[0].0)(2));
    let b: F = unsafe { transmute_copy(&d) };
    println!("{}", b(3));
    let p = &d as *const Deep<F> as *const F;
    println!("{}", unsafe { (*p)(4) });
    let (x, y) = through(f, Wrapper(f));
    println!("{} {}", x(5), y.0(6));
}
fn main() {
    wrap(|x| x + 10);
    wrap(|x| x * 10);
    let e = through(7u32, Wrapper(8u32));
    println!("{} {}", e.0, e.1.0);
}
