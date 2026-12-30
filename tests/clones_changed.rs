// A part that was moved out of a cloned enum and then changed by way of an index, a field or a pattern: the clones stay as they were.
// (Each has an enum of its own: one pattern that changes an enum from the inside, and no clones of that share anything.)
use std::mem;
#[derive(Clone, Debug)] struct P { x: i32, y: (i32, i32), l: Vec<i32> }
#[derive(Clone, Copy, Debug)] struct C { x: i32, y: (i32, i32) }
#[derive(Clone, Debug)] enum A { N, L(Vec<i32>) }
#[derive(Clone, Debug)] enum B { N, L(Vec<i32>) }
#[derive(Clone, Debug)] enum D { N, L(Vec<i32>, i32) }
#[derive(Clone, Debug)] enum E { N, L(Vec<i32>) }
#[derive(Clone, Debug)] enum F { N, P(P) }
#[derive(Clone, Debug)] enum G { N, T((i32, String)) }
#[derive(Clone, Debug)] enum H { N, S { c: Vec<C>, p: P } }
#[derive(Clone, Debug)] enum I { N, L(Vec<Option<i32>>) }
#[derive(Clone, Debug)] enum J { N, L([Vec<i32>; 2]) }
fn inc(n: &mut i32) { *n += 1; }
fn a(x: A) -> usize { match x { A::L(mut v) => { v[0] += 5; v.len() } A::N => 0 } }
fn b(x: B) -> i32 { if let B::L(mut v) = x { (v[0], _) = (7, 0); mem::swap(&mut v[1], &mut 9); v[0] + v[1] } else { 0 } }
fn d(x: D) -> i32 { match x { D::L(mut v, n) if v[0] < 5 => { inc(&mut v[0]); v[0] + n } D::L(mut v, _) => { v[0] = 0; v[0] } D::N => 0 } }
fn e(x: E) -> i32 { match x { E::L(mut v) => { let r = &mut v[0]; *r = 8; [v[1], v[0]] = [v[0], v[1]]; v[1] } E::N => 0 } }
fn f(x: F) -> i32 { match x { F::P(mut p) => { p.x = 9; p.y.0 += 1; inc(&mut p.y.1); p.l[0] = 5; p.x + p.y.0 + p.y.1 } F::N => 0 } }
fn g(x: G) -> i32 { match x { G::T(mut t) => { t.0 += 1; t.0 } G::N => 0 } }
fn h(x: H) -> i32 { match x { H::S { mut c, mut p } => { c[0].y.1 = 6; c[1].x += 1; p.y = (3, 4); (|| p.x = 8)(); c[0].y.1 + p.x } H::N => 0 } }
fn i(x: I) -> i32 { match x { I::L(mut v) => { if let Some(n) = &mut v[0] { *n = 7; } match v[1] { Some(ref mut n) => *n += 1, None => {} } v[0].unwrap() } I::N => 0 } }
fn j(x: J) -> i32 { match x { J::L(mut v) => { v[1][0] = 6; v[0].push(1); v[1][0] } J::N => 0 } }
fn main() {
    let p = P { x: 1, y: (2, 3), l: vec![4] };
    let c = C { x: 1, y: (2, 3) };
    let (x, y) = (A::L(vec![1, 2]), A::N);
    println!("{} {} {:?} {}", a(x.clone()), a(x.clone()), x, a(y));
    let (x, y) = (B::L(vec![1, 2]), B::N);
    println!("{} {} {:?} {}", b(x.clone()), b(x.clone()), x, b(y));
    let (x, y) = (D::L(vec![4, 2], 1), D::N);
    println!("{} {} {:?} {}", d(x.clone()), d(x.clone()), x, d(y));
    let (x, y) = (E::L(vec![1, 2]), E::N);
    println!("{} {} {:?} {}", e(x.clone()), e(x.clone()), x, e(y));
    let (x, y) = (F::P(p.clone()), F::N);
    println!("{} {} {:?} {}", f(x.clone()), f(x.clone()), x, f(y));
    let (x, y) = (G::T((1, "t".into())), G::N);
    println!("{} {} {:?} {}", g(x.clone()), g(x.clone()), x, g(y));
    let (x, y) = (H::S { c: vec![c, c], p }, H::N);
    println!("{} {} {:?} {}", h(x.clone()), h(x.clone()), x, h(y));
    let (x, y) = (I::L(vec![Some(1), Some(2)]), I::N);
    println!("{} {} {:?} {}", i(x.clone()), i(x.clone()), x, i(y));
    let (x, y) = (J::L([vec![1], vec![2]]), J::N);
    println!("{} {} {:?} {}", j(x.clone()), j(x.clone()), x, j(y));
}
