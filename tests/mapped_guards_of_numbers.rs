// Ref::map and its kind get and give numbers and references.
use std::cell::*; use std::sync::Mutex;
fn id<T>(x: &T) -> &T { x }
fn main() {
    let r = RefCell::new(5i64);
    { let mut m = RefMut::map(r.borrow_mut(), |x| { *x += 1; x }); *m += 1; }
    { let m = Ref::map(r.borrow(), |x| x); println!("{} {}", *m, *m + 1); }
    { let m = Ref::map(r.borrow(), id); println!("{}", m); }
    let q = RefCell::new(&7i64);
    { let m = Ref::map(q.borrow(), |x| x); println!("{} {}", *m, **m + 1); }
    { let m = Ref::map(q.borrow(), |x| *x); println!("{} {}", *m, *m + 1); }
    { let mut m = RefMut::map(q.borrow_mut(), |x| { *x = &8; x }); println!("{}", m); *m = &9; }
    println!("{:?}", q);
    let mut a = 1; let q = RefCell::new(&mut a);
    { let mut m = RefMut::map(q.borrow_mut(), |x| { **x += 1; x }); **m += 1; println!("{}", m); }
    { let mut m = RefMut::map(q.borrow_mut(), |x| { **x += 1; &mut **x }); *m += 1; println!("{}", m); }
    { let m = Ref::map(q.borrow(), |x| x); println!("{}", **m); }
    let (o, p) = (RefCell::new((1i64, 2i64)), RefCell::new(Some(3i64)));
    { let (a, b) = Ref::map_split(o.borrow(), |x| (&x.0, &x.1)); println!("{a} {b}"); }
    { let (mut a, mut b) = RefMut::map_split(o.borrow_mut(), |x| (&mut x.0, &mut x.1)); *a += 5; *b += 6; }
    println!("{:?} {:?}", o, Ref::filter_map(p.borrow(), |x| x.as_ref()).map(|m| *m).ok());
    if let Ok(mut m) = RefMut::filter_map(p.borrow_mut(), |x| x.as_mut()) { *m += 1; }
    println!("{:?} {}", p, Mutex::new(1).lock().unwrap());
}
