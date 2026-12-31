use std::cell::Cell;
struct S { b: Box<[Cell<i32>]> }
fn cl(q: &Box<[Cell<i32>]>) -> Box<[Cell<i32>]> { q.clone() }
fn main() { more();
    let x: Box<[Cell<i32>]> = vec![Cell::new(1)].into_boxed_slice(); let y = &x; 
    let z: Box<[Cell<i32>]> = y.clone(); z[0].set(2); println!("{}", x[0].get());
    let z = cl(&x); z[0].set(3); println!("{}", x[0].get());
    let z = Clone::clone(y); z[0].set(4); println!("{}", x[0].get());
    let z = (*y).clone(); z[0].set(5); println!("{}", x[0].get());
    let s = S { b: x }; let t = &s; let z = t.b.clone(); z[0].set(6); println!("{}", s.b[0].get());
    let z = (&t.b).clone(); z[0].set(6); println!("{}", s.b[0].get());
    let o = Some(&s.b).cloned().unwrap(); o[0].set(7); println!("{}", s.b[0].get());
    let l: Vec<Box<[Cell<i32>]>> = vec![s.b]; let m: Vec<_> = l.iter().map(|b| b.clone()).collect(); m[0][0].set(8); println!("{}", l[0][0].get());
    let m: Vec<_> = l.iter().cloned().collect(); m[0][0].set(9); println!("{}", l[0][0].get());
    if let Some(b) = l.first() { let k = b.clone(); k[0].set(10); println!("{}", l[0][0].get()); }
    let sl: &[Cell<i32>] = &l[0]; let d = sl.clone(); d[0].set(11); println!("{}", l[0][0].get());
}
trait P { fn bc(&self) -> Box<dyn P>; fn n(&self) -> i32; } struct Q(i32); impl P for Q { fn bc(&self) -> Box<dyn P> { Box::new(Q(self.0 + 1)) } fn n(&self) -> i32 { self.0 } } impl Clone for Box<dyn P> { fn clone(&self) -> Self { self.bc() } }
pub fn more() {
    let t: Box<str> = "abc".into(); let r = &t; let mut u: Box<str> = r.clone(); u.make_ascii_uppercase(); println!("{t} {u}"); let f = |q: &Box<str>| q.clone(); let mut k = f(&t); k.make_ascii_uppercase(); println!("{t} {k}");
    let p: Box<std::path::Path> = std::path::Path::new("a/b").into(); let pp = &p; let ppp: Box<std::path::Path> = pp.clone(); println!("{:?}", ppp);
    let d: Box<dyn P> = Box::new(Q(1)); let e = &d; println!("{}", e.clone().n()); let g = |x: &Box<dyn P>| x.clone(); println!("{}", g(&d).n());
    let s: &str = "x"; let ss = &s; let z: &str = ss.clone(); println!("{z}"); let v: &[i32] = &[1]; let vv = &v; println!("{:?}", vv.clone());
    let a: Box<[String]> = Box::new(["a".to_string()]); let b = &a; let mut c = b.clone(); c[0].push('!'); println!("{:?} {:?}", a, c); let mut w = Some(&a).cloned().unwrap(); w[0].push('?'); println!("{:?} {:?}", a, w); let mut o = b.to_owned(); o[0].push('.'); println!("{:?} {:?}", a, o);
    let x: Box<Box<[String]>> = Box::new(a); let y = &x; let mut z = y.clone(); z[0].push('#'); println!("{:?} {:?}", x, z);
}
