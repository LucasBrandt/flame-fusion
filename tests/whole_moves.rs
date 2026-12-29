struct D(&'static str); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
enum S { Open { a: D, n: i32 }, Op(D, D), Nil }
fn keep(v: &mut Vec<S>) -> bool { match v.pop() { Some(s @ S::Open { .. }) => { v.push(s); true } Some(S::Op(a, _)) => { println!("op {}", a.0); false } _ => false } }
fn one(x: S) -> Option<S> { match x { s @ (S::Open { n: 1, .. } | S::Nil) => Some(s), S::Open { a, .. } => { println!("other {}", a.0); None } s @ S::Op(..) => Some(s) } }
fn two(p: (S, D)) -> S { match p { (s @ S::Op(..), d) => { println!("with {}", d.0); s } (s, _) => s } }
fn main() { more(); drop(same(S::Nil)); drop(same(S::Op(D("o1"), D("o2")))); println!("same");
    let mut v = vec![S::Op(D("x"), D("y")), S::Open { a: D("a"), n: 2 }]; println!("{} {}", keep(&mut v), v.len()); println!("{} {}", keep(&mut v), v.len()); v.pop(); println!("{} {}", keep(&mut v), v.len()); println!("{}", keep(&mut v));
    let k = one(S::Open { a: D("k"), n: 1 }); println!("kept"); one(S::Open { a: D("m"), n: 3 }); one(S::Op(D("p"), D("q"))); drop(k);
    let s = two((S::Op(D("r"), D("s")), D("t"))); println!("got"); drop(s); two((S::Nil, D("u"))); if let Some(s @ S::Op(..)) = Some(S::Op(D("1"), D("2"))) { println!("in"); let _s = s; println!("out"); } println!("end");
}
struct H { s: S, t: (S, i32) }
pub fn more() {
    let h = H { s: S::Op(D("h1"), D("h2")), t: (S::Nil, 1) }; let r = match h.s { s @ S::Op(..) => { println!("a"); s } s => s }; println!("b"); match h.t.0 { S::Nil => println!("nil"), s => { println!("c"); drop(s) } } drop(r); println!("d");
    let x = S::Op(D("i1"), D("i2")); if let s @ S::Op(..) = x { println!("e"); drop(s); println!("f"); } println!("g");
    let x = S::Op(D("j1"), D("j2")); if let s @ S::Open { .. } = x { println!("e"); drop(s); println!("f"); } println!("g");
    let x = S::Nil; let y = S::Op(D("k1"), D("k2")); let S::Op(a, _) = y else { return }; println!("l"); drop(a); println!("m"); let _ = x;
    let q = (D("q1"), D("q2")); let w @ (_, _) = q; println!("w"); drop(w); println!("z");
}
pub fn same(s: S) -> S { let s = match s { S::Nil => S::Op(D("n1"), D("n2")), s => { println!("in same"); s } }; let s @ (S::Op(..) | S::Nil | S::Open { .. }) = s; s }
