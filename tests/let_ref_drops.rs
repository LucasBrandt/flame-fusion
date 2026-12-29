// What `let ref x = make()` and `let ref mut x = make()` keep is dropped once, at the end.
#[derive(Debug, PartialEq)] struct R { v: Vec<u8> } impl Drop for R { fn drop(&mut self) { println!("drop {:?}", self.v); } }
fn req(n: u8) -> R { R { v: vec![n] } }
fn all(r: &R) { println!("{}", r.v.len()); }
fn main() {
    let ref r = req(1); all(r);
    for s in &[1u8, 2] { println!("{}", *r == req(*s)); }
    let ref r = req(2); all(r);
    for s in &[1u8, 2] { if *r != req(*s) { println!("no"); } }
    let ref mut x = req(3); x.v.push(4); all(x);
    let (ref a, ref b) = (req(5), req(6)); all(a); all(b); let y = &r.v; println!("{:?}", y);
    more(); consts(); println!("end");
}
#[derive(Debug)] enum E { A(R), B }
fn more() { let ref mut e = E::A(req(7)); if let E::A(r) = e { r.v.push(1); } let ref mut o = Some(req(8)); o.as_mut().unwrap().v.push(2); let ref f = E::A(req(9)); println!("{:?} {:?} {:?}", e, o, f); *e = E::B; let ref mut q = id(E::A(req(10))); println!("{:?}", q); }
fn id<T>(x: T) -> T { x }
struct K { list: Vec<R>, one: Option<R> } const K0: K = K { list: Vec::new(), one: None }; static S: K = K0;
fn consts() { for i in 0..2 { let ref k = K0; println!("{} {}", k.list.len(), k.one.is_none()); let ref mut m = K0; m.list.push(req(20 + i)); m.one = Some(req(30)); let ref s = S; println!("{} {}", s.list.len(), m.list.len()); } }
