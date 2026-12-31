use std::cell::{RefCell, RefMut, Ref}; use std::mem; use std::sync::{Mutex, MutexGuard, RwLock};
struct H<'a> { g: RefMut<'a, i32>, o: Option<RefMut<'a, i32>> }
fn sw<T>(a: &mut T, b: &mut T) { mem::swap(a, b); }
fn main() {
    let (a, b, c) = (RefCell::new(1), RefCell::new(2), RefCell::new(3));
    { let (mut x, mut y) = (a.borrow_mut(), b.borrow_mut()); mem::swap(&mut x, &mut y); *x += 10; println!("{} {}", *x, *y); drop(x); println!("{:?} {:?}", a.try_borrow().is_ok(), b.try_borrow().is_ok()); } println!("{a:?} {b:?}");
    { let (mut x, mut y) = (a.borrow_mut(), b.borrow_mut()); mem::swap(&mut *x, &mut *y); drop(x); println!("{:?} {:?}", a.try_borrow().is_ok(), b.try_borrow().is_ok()); } println!("{a:?} {b:?}");
    { let (mut x, mut y) = (a.borrow_mut(), b.borrow_mut()); sw(&mut x, &mut y); *y = 77; drop(y); println!("{a:?} {b:?}"); } println!("{a:?} {b:?}");
    { let mut l = vec![a.borrow_mut(), b.borrow_mut()]; let old = mem::replace(&mut l[0], c.borrow_mut()); println!("{} {}", *old, *l[0]); drop(old); println!("{:?} {:?}", a.try_borrow().is_ok(), c.try_borrow().is_ok()); *l[0] += 5; l.swap(0, 1); *l[0] += 100; } println!("{a:?} {b:?} {c:?}");
    { let mut l = [a.borrow_mut(), b.borrow_mut()]; let mut z = c.borrow_mut(); mem::swap(&mut l[1], &mut z); *z = 0; *l[1] = 9; let i = 0; let old = mem::replace(&mut l[i], z); println!("{}", *old); drop(old); println!("{:?} {:?}", a.try_borrow().is_ok(), b.try_borrow().is_ok()); } println!("{a:?} {b:?} {c:?}");
    { let mut h = H { g: a.borrow_mut(), o: Some(b.borrow_mut()) }; let old = mem::replace(&mut h.g, c.borrow_mut()); drop(old); println!("{}", a.try_borrow().is_ok()); mem::swap(&mut h.g, h.o.as_mut().unwrap()); *h.g = 50; let t = mem::take(&mut h.o); println!("{:?}", t.map(|g| *g)); println!("{} {}", b.try_borrow().is_ok(), c.try_borrow().is_ok()); } println!("{a:?} {b:?} {c:?}");
    let (m, n) = (Mutex::new(vec![1]), Mutex::new(vec![2])); { let (mut x, mut y) = (m.lock().unwrap(), n.lock().unwrap()); mem::swap(&mut x, &mut y); x.push(7); drop(x); println!("{} {}", m.try_lock().is_ok(), n.try_lock().is_ok()); let mut v: Vec<MutexGuard<Vec<i32>>> = vec![y]; let o = mem::replace(&mut v[0], n.lock().unwrap()); drop(o); println!("{} {}", m.try_lock().is_ok(), n.try_lock().is_ok()); } println!("{m:?} {n:?}");
    let w = RwLock::new(1); { let (mut r, s) = (a.borrow(), b.borrow()); let mut s = s; mem::swap(&mut r, &mut s); println!("{r} {s}"); let q: Ref<i32> = mem::replace(&mut r, c.borrow()); println!("{q} {r}"); let mut e = w.write().unwrap(); *e += 1; } println!("{w:?}");
}
