// A `&mut` that derefs on its way out of a block, once.
#![allow(dangerous_implicit_autorefs)]
use std::mem::ManuallyDrop;
use std::ops::{Deref, DerefMut};
use std::ptr::NonNull;
#[derive(Debug)]
struct D(i32);
struct I<T> {
    v: ManuallyDrop<T>,
    n: i32,
}
struct B<T>(T);
impl<T> Deref for B<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
impl<T> DerefMut for B<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}
struct J<T> {
    v: B<T>,
}
struct R<T>(NonNull<I<T>>);
fn m1<T>(c: bool, x: &mut I<T>, y: &mut I<T>) -> usize {
    let o = Some(if c { &mut x.v } else { &mut y.v });
    let o: Option<&mut T> = o.map(|v| &mut **v);
    o.is_some() as usize
}
fn m2<'a, T>(c: bool, x: &'a mut I<T>, y: &'a mut I<T>) -> Option<&'a mut T> {
    Some(if c { &mut x.v } else { &mut y.v })
}
fn m3<'a, T>(c: u8, x: &'a mut I<T>, y: &'a mut I<T>) -> Result<&'a mut T, ()> {
    Ok(match c {
        0 => &mut x.v,
        1 => {
            let z = &mut y.v;
            z
        }
        _ => return Err(()),
    })
}
fn m4(s: &mut Vec<i32>) -> Option<&mut [i32]> {
    Some({
        s.push(1);
        s
    })
}
impl<T> R<T> {
    fn a(&mut self) -> Option<&mut T> {
        Some(unsafe { &mut (*self.0.as_ptr()).v })
    }
    fn b(&mut self) -> &mut T {
        unsafe { &mut (*self.0.as_ptr()).v }
    }
    fn c(&self) -> &T {
        unsafe { &(*self.0.as_ptr()).v }
    }
    fn d(&self) -> Option<&T> {
        Some(unsafe { &self.0.as_ref().v })
    }
    fn e(&mut self) -> &mut T {
        unsafe { &mut self.0.as_mut().v }
    }
}
fn f<T>(x: &mut I<T>) -> &mut T {
    &mut x.v
}
fn g<T>(x: &mut J<T>) -> Option<&mut T> {
    Some(&mut x.v)
}
fn h<T>(x: *mut J<T>) -> &'static mut T {
    unsafe { &mut (*x).v }
}
fn main() {
    let (mut a, mut b) = (
        I {
            v: ManuallyDrop::new(D(1)),
            n: 0,
        },
        I {
            v: ManuallyDrop::new(D(2)),
            n: 0,
        },
    );
    println!("{}", m1(true, &mut a, &mut b));
    m2(false, &mut a, &mut b).unwrap().0 += 5;
    m3(1, &mut a, &mut b).unwrap().0 += 5;
    m3(0, &mut a, &mut b).unwrap().0 += 5;
    println!("{:?} {:?}", a.v, b.v);
    println!("{}", m3(2, &mut a, &mut b).is_err());
    println!("{:?}", m4(&mut vec![3]));
    let p = NonNull::from(Box::leak(Box::new(I {
        v: ManuallyDrop::new(D(1)),
        n: 1,
    })));
    let mut r = R(p);
    r.a().unwrap().0 += 1;
    r.b().0 += 1;
    r.e().0 += 1;
    println!("{:?} {:?}", r.c(), r.d());
    let q = unsafe { &mut *p.as_ptr() };
    f(q).0 += 1;
    println!("{:?} {}", q.v, q.n);
    let p = NonNull::from(Box::leak(Box::new(I {
        v: ManuallyDrop::new(1),
        n: 1,
    })));
    let mut r = R(p);
    *r.a().unwrap() += 1;
    *r.b() += 1;
    *r.e() += 1;
    println!("{:?} {:?}", r.c(), r.d());
    let q = unsafe { &mut *p.as_ptr() };
    *f(q) += 1;
    println!("{:?}", q.v);
    let mut j = J { v: B(D(5)) };
    g(&mut j).unwrap().0 += 1;
    h(&mut j).0 += 1;
    println!("{:?}", j.v.0);
    let mut j = J { v: B(5) };
    *g(&mut j).unwrap() += 1;
    *h(&mut j) += 1;
    println!("{:?}", *j.v);
}
