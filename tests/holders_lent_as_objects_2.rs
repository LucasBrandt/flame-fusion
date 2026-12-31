// The same by patterns, methods of either type, Holders in Holders and in lists.
use std::fmt::Debug;
trait Shape { fn area(&self) -> i64; fn grow(&mut self); fn put(&mut self, n: i64); }
impl Shape for bool { fn area(&self) -> i64 { *self as i64 } fn grow(&mut self) { *self = !*self } fn put(&mut self, n: i64) { *self = n > 0 } }
impl Shape for u8 { fn area(&self) -> i64 { *self as i64 } fn grow(&mut self) { *self += 1 } fn put(&mut self, n: i64) { *self = n as u8 } }
impl Shape for String { fn area(&self) -> i64 { self.len() as i64 } fn grow(&mut self) { self.push('x') } fn put(&mut self, n: i64) { *self = n.to_string() } }
#[derive(Debug)] struct H<T: ?Sized>(i32, T);
#[derive(Debug)] struct N<T: ?Sized> { a: i32, h: H<T> }
impl<T: ?Sized + Shape> H<T> { fn all(&mut self) -> i64 { self.1.grow(); self.0 += 1; self.1.area() * 10 + self.0 as i64 } }
impl H<dyn Shape> { fn only(&mut self) -> i64 { self.1.put(1); self.1.area() } fn tail(&mut self) -> &mut dyn Shape { &mut self.1 } }
impl H<bool> { fn flip(&mut self) -> bool { let r: &mut H<dyn Shape> = self; r.1.grow(); self.1 } fn twice(&mut self) { poke(self); poke(self); if self.1 { println!("on") } else { println!("off") } } }
fn poke(h: &mut H<dyn Shape>) -> i64 { h.all() }
fn pats(h: &mut H<dyn Shape>) { let H(n, x) = h; *n += 1; x.grow(); println!("{} {}", n, x.area()); match h { H(5, x) => x.put(0), H(_, x) => x.put(7) } if let H(ref mut n, ref mut x) = *h { *n = 3; x.grow() } }
fn nested(h: &mut N<dyn Shape>) { h.a += 1; h.h.1.grow(); h.h.0 -= 1; println!("{}", poke(&mut h.h)); pats(&mut h.h) }
fn all<T: Debug>(h: &mut H<T>, f: impl Fn(&mut H<T>)) { f(h); println!("{:?}", h); f(h); println!("{:?}", h.1) }
fn main() {
    let mut b = H(0, true); poke(&mut b); println!("{}", if b.1 { "t" } else { "f" }); println!("{}", b.flip()); b.twice(); println!("{:?}", b);
    { let r: &mut H<dyn Shape> = &mut b; println!("{}", r.only()); r.tail().grow(); println!("{}", r.1.area()); }
    println!("{} {}", b.1, !b.1); pats(&mut b); println!("{}", b.1 as i32 + b.0);
    let mut n = N { a: 1, h: H(2, false) }; nested(&mut n); println!("{:?} {}", n, n.h.1 || false); if n.h.1 { println!("T") }
    let mut n = N { a: 1, h: H(2, 9u8) }; nested(&mut n); println!("{:?} {}", n, n.h.1 + 1);
    let mut n = N { a: 1, h: H(2, String::from("q")) }; nested(&mut n); println!("{:?} {}", n, n.h.1.clone() + "!");
    all(&mut H(0, 7u8), |h| { poke(h); }); all(&mut H(0, false), |h| { poke(h); });
    let mut v = vec![H(0, 1u8), H(1, 2)]; for h in &mut v { poke(h); pats(h); } println!("{:?} {}", v, v.iter().map(|h| h.1 as i32).sum::<i32>());
    let mut v: Vec<Box<H<dyn Shape>>> = vec![Box::new(H(0, 1u8)), Box::new(H(1, true)), Box::new(H(2, String::new()))];
    for h in v.iter_mut() { println!("{}", poke(h)); pats(h); println!("{} {}", h.1.area(), h.0); }
    let mut two = (H(0, 1u8), H(0, false)); let r: [&mut H<dyn Shape>; 2] = [&mut two.0, &mut two.1]; for h in r { poke(h); } println!("{:?} {}", two, two.1.1 && two.0.1 == 2);
    let mut o = Some(H(0, false)); if let Some(h) = &mut o { poke(h); } println!("{}", o.as_ref().map_or(9, |h| if h.1 { 1 } else { 0 })); if let Some(H(_, true)) = o { println!("true!") }
    let mut b = H(0, false); { let f = |h: &mut H<dyn Shape>| h.1.grow(); f(&mut b); } let H(_, x) = b; println!("{}", if x { "x" } else { "y" });
}
