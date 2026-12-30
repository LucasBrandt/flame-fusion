// Where the number or enum in a Box is, wherever the Box goes.

mod part_e {
#[derive(Debug, PartialEq)] enum E { A(i32), B }
impl Clone for E { fn clone(&self) -> E { print!("clone "); match self { E::A(n) => E::A(n + 1), E::B => E::B } } }
#[derive(Debug, Clone)] struct S { a: Box<E>, b: Option<Box<char>>, c: Vec<Box<u8>> }
struct D(&'static str); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
enum T { One(D), Two(D, D), No }
fn at<T>(b: &Box<T>) -> usize { &**b as *const T as usize }
fn put(b: &mut Box<i32>, n: i32) { **b += n; }
pub fn main() {
    let b = Box::new(E::A(1));
    let p = &*b as *const E;
    let c = b.clone();
    println!("{:?} {:?} {}", b, c, p == &*c as *const E);
    let moved = b;
    println!("{}", p == &*moved as *const E);
    let s = S { a: moved, b: Some(Box::new('x')), c: vec![Box::new(1), Box::new(2)] };
    println!("{} {}", p == &*s.a as *const E, at(&s.a) == p as usize);
    let t = s.clone();
    println!("{:?} {}", t, at(&s.c[0]) == at(&t.c[0]));
    let r = Box::new(&5); let q = r.clone(); println!("{}", at(&r) == at(&q));
    let mut n = Box::new(3); let np = &mut *n as *mut i32; put(&mut n, 4); unsafe { *np += 1; } println!("{n} {}", *n + 1);
    let mut m = n; *m += 1; println!("{m} {}", unsafe { *np });
    let raw = Box::into_raw(m); println!("{}", raw == np); let back = unsafe { Box::from_raw(raw) }; println!("{} {back}", at(&back) == np as usize);
    let inner = *back; println!("{inner}");
    let x = Box::new(T::Two(D("a"), D("b"))); let xp = &*x as *const T; let y = x; println!("{}", &*y as *const T == xp);
    match *y { T::One(d) => println!("one {}", d.0), T::Two(d, _) => println!("two {}", d.0), T::No => {} }
    let mut z = Box::new(T::One(D("z"))); let zp = &mut *z as *mut T; unsafe { *zp = T::No; } drop(z);
    let mut w = Box::new(Some(D("w"))); let got = w.take(); println!("{}", w.is_none()); drop(w); drop(got);
    let mut a = Box::new(1); let mut b = Box::new(2); let (pa, pb) = (at(&a), at(&b)); std::mem::swap(&mut a, &mut b); println!("{a} {b} {} {}", at(&a) == pb, at(&b) == pa);
    std::mem::swap(&mut *a, &mut *b); println!("{a} {b} {} {}", at(&a) == pb, at(&b) == pa);
    let old = std::mem::replace(&mut a, Box::new(9)); println!("{old} {a} {}", at(&old) == pb);
    let mut o = Some(old); let t = o.take().unwrap(); println!("{} {:?}", at(&t) == pb, o);
    let l: &'static mut i32 = Box::leak(t); *l += 1; println!("{l} {}", l as *mut i32 as usize == pb);
    let e = Box::new(1u64); let ep = &*e as *const u64; let any: Box<dyn std::any::Any> = e; let e = any.downcast::<u64>().unwrap(); println!("{} {e}", &*e as *const u64 == ep);
}
}

mod part_b {
pub fn main() {
    let v = vec![Box::new(1), Box::new(2)];
    let a = &*v[0] as *const i32;
    let w: Vec<Box<i32>> = v.into_iter().rev().collect();
    println!("{}", a == &*w[1] as *const i32);
}
}

mod part_c {
use std::ptr::NonNull;
struct Node { next: Option<Box<i32>>, }
pub fn main() {
    let mut b = Box::new(1);
    let p = NonNull::from(&mut *b);
    let n = Node { next: Some(b) };
    unsafe { *p.as_ptr() += 1; }
    println!("{:?}", n.next);
    let q = n.next.as_deref().unwrap() as *const i32;
    println!("{}", q == p.as_ptr());
}
}

mod part_i {
pub fn main() {
    let b = Box::new(5i32); let p = &*b as *const i32 as usize; let c = Box::map(b, |x| x as f32 + 0.5); println!("{c} {}", &*c as *const f32 as usize == p);
    let d = Box::map(c, |x| x as f64); println!("{d}");
    struct S(u32); let e = Box::new(S(4)); let p = &*e as *const S as usize; let f = Box::map(e, |s| s.0 + 1); println!("{f} {}", &*f as *const u32 as usize == p);
    let g = Box::map(f, |n| S(n)); println!("{} {}", g.0, &*g as *const S as usize == p);
}
}

fn main() {
    part_e::main();
    part_b::main();
    part_c::main();
    part_i::main();
}
