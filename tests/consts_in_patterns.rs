// A constant in a pattern is only compared with, however it is made up.
#[derive(PartialEq, Debug)] struct Eq2 { n: i32, v: Option<&'static str> } trait Tr: Sized { const NONE: Option<Self>; } impl Tr for Eq2 { const NONE: Option<Self> = None; }
#[derive(PartialEq, Eq, Debug)] struct P { n: i32, s: &'static str } const A: P = P { n: 1, s: "a" }; const O: Option<P> = Some(P { n: 2, s: "b" }); const T: (P, i32) = (P { n: 3, s: "c" }, 1); #[derive(PartialEq, Eq, Debug)] enum E { V(P), W } const E1: E = E::V(P { n: 4, s: "d" }); impl P { const Z: P = P { n: 0, s: "" }; const Y: [P; 1] = [P { n: 9, s: "" }]; }
fn f(p: &P) -> i32 { match p { &A => 1, &P::Z => 2, P { n: 5, .. } => 3, _ => 4 } } fn g(o: Option<P>) -> i32 { match o { O => 1, None => 2, Some(A) => 3, Some(P::Z) => 5, _ => 4 } }
fn main() { println!("{} {} {}", f(&P { n: 1, s: "a" }), f(&P { n: 0, s: "" }), f(&A)); println!("{} {} {} {} {}", g(Some(P { n: 2, s: "b" })), g(None), g(Some(A)), g(O), g(Some(P::Z)));
  println!("{}", matches!((P { n: 3, s: "c" }, 1), T)); println!("{} {}", matches!(E::V(P { n: 4, s: "d" }), E1), matches!(E::W, E1)); println!("{}", matches!([P { n: 9, s: "" }], P::Y)); }
