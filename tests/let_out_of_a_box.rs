// `let P(x): &mut P = &mut b;`, where b is a Box, a Box in a Box or a guard: in a function, a closure, and with what is dropped.
use std::fmt::Debug;
#[derive(Debug)] enum E { A(i32, String), B } #[derive(Debug, Clone, Copy, PartialEq)] struct P(i32, i32);
fn f<T: Debug>(t: T) -> String { format!("{t:?}") }
fn main() {
    let mut b = Box::new((1, String::from("t")));
    let (n, s): &mut (i32, String) = &mut b; *n += 1; s.push('!'); println!("{b:?}");
    let (n, s): &(i32, String) = &b; println!("{n} {s}");
    let mut p = Box::new(P(1, 2)); let P(x, y): &mut P = &mut p; std::mem::swap(x, y); println!("{p:?}");
    let q: &mut P = &mut p; q.0 = 9; *q = P(q.1, q.0); println!("{p:?} {}", f(&p));
    let v = Box::new([1, 2, 3]); let [a, .., c]: &[i32; 3] = &v; println!("{a} {c}");
    let mut bb = Box::new(Box::new(E::A(1, "x".into()))); if let E::A(n, _) = &mut **bb { *n = 7 }
    let E::A(n, s): &mut E = &mut bb else { return }; *n += 1; s.push('y'); println!("{bb:?}"); **bb = E::B; println!("{bb:?}");
    let i = Box::new(5); let j: &i32 = &i; let &k: &i32 = &i; println!("{} {}", j, k); later();
}
struct D(i32, String); impl Drop for D { fn drop(&mut self) { println!("drop {} {}", self.0, self.1) } }
fn later() {
    let mut b = Box::new(D(1, "a".into())); let k = std::rc::Rc::new(D(2, "k".into())); let mut t = Box::new((D(3, "t".into()), 4));
    let mut f = || { let D(n, s): &mut D = &mut b; *n += 10; s.push('c'); let D(m, _): &D = &k; let (d, i): &mut (D, i32) = &mut t; d.0 += *i; *m };
    println!("{} {}", f(), f()); println!("{} {} {}", b.0, b.1, t.0.0);
    let r = &mut b; let D(n, _): &mut D = r; *n = 0; println!("{}", r.0);
    let g = move || { let D(n, s): &D = &b; format!("{n}{s}") }; println!("{}", g()); drop(g); println!("end");
}
