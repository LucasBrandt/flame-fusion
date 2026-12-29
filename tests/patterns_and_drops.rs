#[derive(Debug)] struct L(&'static str); impl Drop for L { fn drop(&mut self) { println!("drop {}", self.0); } }
#[derive(Debug)] struct P { a: L, b: (L, L), n: i32 } #[derive(Debug)] enum E { X(L, L), Y { l: L, m: Box<L> }, Z } fn p() -> P { P { a: L("a"), b: (L("b0"), L("b1")), n: 3 } } fn x() -> E { E::X(L("x0"), L("x1")) } fn y() -> E { E::Y { l: L("l"), m: Box::new(L("m")) } }
fn main() {
 println!("-1"); { let P { ref a, b: (_, ref c), .. } = p(); println!("{} {}", a.0, c.0); }
 println!("-2"); { let t = p(); let P { b: (x, _), .. } = t; println!("{} {}", x.0, t.a.0); }
 println!("-3"); { let t = p(); let P { ref a, b: (x, _), n } = t; println!("{} {} {n}", a.0, x.0); }
 println!("-4"); { match x() { E::X(a, _) => println!("{}", a.0), _ => {} } println!("after"); }
 println!("-5"); { let e = x(); match e { E::X(ref a, _) => println!("{}", a.0), _ => {} } println!("after"); }
 println!("-6"); { let e = x(); if let E::X(a, _) = e { println!("{}", a.0) } println!("after"); }
 println!("-7"); { let e = y(); match e { E::Y { m, .. } => println!("{}", m.0), _ => {} } println!("after"); }
 println!("-8"); { let mut e = x(); if let E::X(ref mut a, _) = e { *a = L("new"); } println!("{e:?}"); }
 println!("-9"); { let mut e = y(); while let E::Y { l, m } = e { println!("{} {}", l.0, m.0); e = E::Z; } println!("after"); }
 println!("-10"); { let v = vec![L("v0"), L("v1"), L("v2")]; if let [first, .., last] = &v[..] { println!("{} {}", first.0, last.0) } let [a, ..] = <[L; 3]>::try_from(v).unwrap(); println!("{}", a.0); }
 println!("-11"); { let t = (p(), 1); let (P { a, .. }, _) = t; drop(a); println!("{}", t.0.b.0.0); }
 println!("-12"); { let o = Some(p()); let Some(P { a, n, .. }) = o else { panic!() }; println!("{} {n}", a.0); }
 println!("-13"); { let o = Some(x()); if let Some(E::X(a, _) | E::Y { l: a, .. }) = o { println!("{}", a.0); } println!("after"); }
 println!("-14"); { let t = (L("t0"), L("t1")); let (a, b); (a, b) = t; println!("{} {}", b.0, a.0); }
 println!("-15"); { let mut a = L("o1"); let mut b = L("o2"); (a, _) = (L("n1"), L("n2")); println!("{}", a.0); (b, a) = (a, b); println!("{} {}", a.0, b.0); }
 println!("-16"); { let whole @ P { n, .. } = p(); println!("{} {n}", whole.a.0); }
 println!("-17"); { for (i, P { a, .. }) in vec![p(), p()].into_iter().enumerate() { println!("{i} {}", a.0); } }
 println!("-18"); { let f = |P { a, b: (_, c), .. }: P| println!("{} {}", a.0, c.0); f(p()); println!("after"); }
 println!("-19"); { fn g((a, _): (L, L), _: L) { println!("{}", a.0) } g((L("g0"), L("g1")), L("g2")); }
 println!("-20"); { let b = Box::new((L("bx0"), L("bx1"))); let (l, _) = *b; println!("{}", l.0); }
 println!("-21"); { let e = x(); let r = match &e { E::X(a, b) if a.0 == "no" => b, E::X(_, b) => b, _ => unreachable!() }; println!("{}", r.0); }
}
