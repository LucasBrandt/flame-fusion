use std::cell::*; use std::sync::*; use std::ops::{Deref, DerefMut};
fn sw<T>(x: &mut T, y: &mut T) { std::mem::swap(x, y); }
fn inc(x: &mut u32) { *x += 1; } fn push(v: &mut Vec<u32>, n: u32) { v.push(n); }
fn through(g: &mut RefMut<u32>) { **g += 5; inc(g); inc(&mut *g); inc(&mut **g); } fn th2(g: &mut RefMut<'_, Vec<u32>>) { g.push(1); push(g, 2); push(&mut *g, 3); push(&mut **g, 4); g[0] = 9; }
fn put<'a>(g: &mut RefMut<'a, u32>, h: RefMut<'a, u32>) { *g = h; **g += 100; } fn lk<'a>(g: &mut MutexGuard<'a, u32>, m: &'a Mutex<u32>) { *g = m.lock().unwrap(); **g += 1; }
fn dm<T: DerefMut<Target = u32>>(t: &mut T) { **t += 1; } fn rd<T: Deref<Target = u32>>(t: &T) -> u32 { **t }
struct H<'a> { g: RefMut<'a, u32>, v: RefMut<'a, Vec<u32>> } impl H<'_> { fn t(&mut self) { *self.g += 1; self.v.push(3); inc(&mut self.g); push(&mut self.v, 7); let x = &mut self.v; x.push(8); x[0] += 1; for i in x.iter_mut() { *i += 1; } } }
fn main() {
    let (c, d) = (RefCell::new(1), RefCell::new(2)); sw(&mut c.borrow_mut(), &mut d.borrow_mut()); println!("{:?} {:?}", c, d);
    { let (mut x, mut y) = (c.borrow_mut(), d.borrow_mut()); std::mem::swap(&mut x, &mut y); *x = 10; *y = 20; sw(&mut *x, &mut *y); sw(&mut x, &mut y); *x += 1; } println!("{:?} {:?}", c, d);
    { let (mut x, mut y) = (c.borrow_mut(), d.borrow_mut()); std::mem::swap(&mut x as &mut u32, &mut y); std::mem::swap::<u32>(&mut x, &mut y); std::mem::swap(x.deref_mut(), y.deref_mut()); } println!("{:?} {:?}", c, d);
    { let mut x = c.borrow_mut(); through(&mut x); dm(&mut x); println!("{}", rd(&x)); put(&mut x, d.borrow_mut()); println!("{:?}", c.try_borrow().is_ok()); } println!("{:?} {:?}", c, d);
    let v = RefCell::new(vec![1]); { let mut g = v.borrow_mut(); th2(&mut g); { let r = &mut g; r.push(5); r.extend([6]); r.sort(); println!("{:?} {}", r, r.len()); } } th2(&mut v.borrow_mut()); println!("{:?}", v);
    { let mut h = H { g: c.borrow_mut(), v: v.borrow_mut() }; h.t(); let H { g, v } = &mut h; **g += 1; v.push(1); inc(g); push(v, 2); } println!("{:?} {:?}", c, v);
    let (m, n) = (Mutex::new(1), Mutex::new(2)); { let mut g = m.lock().unwrap(); lk(&mut g, &n); println!("{}", m.try_lock().is_ok()); println!("{}", n.try_lock().is_ok()); } println!("{:?} {:?}", m, n); std::mem::swap(&mut m.lock().unwrap(), &mut n.lock().unwrap()); println!("{:?} {:?}", m, n); std::mem::swap(&mut *m.lock().unwrap(), &mut *n.lock().unwrap()); println!("{:?} {:?}", m, n);
    let r = RwLock::new(5); { let mut w = r.write().unwrap(); let q = &mut w; **q += 1; inc(q); dm(q); } println!("{:?}", r);
    let cs = [RefCell::new(1), RefCell::new(2), RefCell::new(3)]; { let mut gs: Vec<RefMut<u32>> = cs.iter().map(|c| c.borrow_mut()).collect(); for g in &mut gs { **g += 1; } for g in gs.iter_mut() { inc(g); } gs.swap(0, 2); gs.reverse(); if let Some(g) = gs.first_mut() { **g *= 2; } *gs[1] += 50; inc(&mut gs[2]); let l = gs.pop().unwrap(); gs[0] = l; } println!("{:?}", cs);
    { let mut o = Some(c.borrow_mut()); if let Some(g) = &mut o { **g = 1; inc(g); } if let Some(g) = o.as_mut() { **g += 1; } *o.as_deref_mut().unwrap() += 1; let mut t = o.take().unwrap(); *t += 1; drop(t); println!("{:?} {}", o.is_none(), c.try_borrow().is_ok()); }
    let p = RefCell::new((1, vec![2])); { let mut g = p.borrow_mut(); let (a, b) = &mut *g; *a += 1; b.push(1); let g2 = &mut g; g2.0 += 1; g2.1.push(4); let mut m = RefMut::map(g, |x| &mut x.0); *m += 1; let r = &mut m; **r += 1; } println!("{:?}", p);
    let old = std::mem::replace(&mut *c.borrow_mut(), 77); println!("{} {}", old, std::mem::take(&mut *d.borrow_mut())); { let mut g = c.borrow_mut(); let o = std::mem::replace(&mut g, d.borrow_mut()); println!("{}", *o); drop(o); *g = 4; println!("{}", c.try_borrow_mut().is_ok()); } println!("{:?} {:?}", c, d);
}
