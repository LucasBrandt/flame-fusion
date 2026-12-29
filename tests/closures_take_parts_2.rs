#[derive(Clone)] struct L(&'static str); impl Drop for L { fn drop(&mut self) { println!("drop {}", self.0); } }
struct P<T> { n: i32, l: T, q: (u8, L) } struct D { n: i32 } impl Drop for D { fn drop(&mut self) { println!("D {}", self.n); } } #[derive(Clone)] enum W<T> { V { a: T, b: u8 } }
fn p(s: &'static str) -> P<L> { P { n: 1, l: L(s), q: (4, L("q")) } }
fn main() {
 { println!("rest"); let t = (L("a"), 2, L("b"), 3u8, L("c")); let c = move || { let (_, n, .., l) = t; println!("{n} {}", l.0) }; println!("made {}", t.3); c(); println!("end"); }
 { println!("nest"); let t = p("a"); let c = move || { let P { q: (k, _), n: m, .. } = t; println!("{k} {m}") }; drop(t.q.1); c(); println!("{}", t.l.0); }
 { println!("ref"); let t = p("a"); let c = move || { let P { ref l, .. } = t; println!("{}", l.0) }; println!("made {}", t.q.1.0); c(); c(); drop(c); println!("end"); }
 { println!("lit"); let mut t = (1, L("a")); let c = move || match t { (1, _) => println!("one"), (_, ref l) => println!("{}", l.0) }; println!("made"); c(); t.0 = 2; println!("{}", t.0); }
 { println!("lit2"); let mut t = (1, L("a")); let c = move || match t { (1, _) => println!("one"), _ => println!("more") }; t = (2, L("b")); c(); println!("{}", t.1.0); }
 { println!("behind"); let t = (1, L("a")); let r = &t; let c = move || { let (n, l) = r; println!("{n} {}", l.0) }; c(); println!("{}", t.1.0); }
 { println!("own"); let mut t = D { n: 1 }; let c = move || { let D { n } = t; println!("{n}") }; println!("made"); t = D { n: 2 }; c(); println!("{}", t.n); }
 { println!("own2"); let t = (D { n: 5 }, 1); let c = move || { let (ref d, _) = t; println!("{}", d.n) }; println!("made"); c(); drop(c); println!("end"); }
 { println!("once"); let t = p("a"); let c = || { let P { l, .. } = t; println!("{}", l.0) }; println!("made"); c(); println!("{} {}", t.n, t.q.1.0); }
 { println!("clone"); let t = (W::V { a: L("a"), b: 3 }, L("z")); let c = move || { let W::V { ref a, b } = t.0; println!("{} {b}", a.0) }; let d = c.clone(); drop(c); println!("cloned"); d(); println!("{}", t.1.0); }
 { println!("copyclone"); let t = (1, L("a")); let c = move || { let (n, _) = t; n }; let d = c; println!("{} {}", c(), d()); println!("{}", t.1.0); }
 { println!("if"); let t = (Some(L("a")), L("b")); let c = move || if let Some(l) = t.0 { println!("{}", l.0) }; println!("made {}", t.1.0); c(); println!("end"); }
 { println!("two"); let t = p("a"); let c = move || { let P { n, .. } = t; let (_, ref l) = t.q; println!("{n} {}", l.0) }; println!("{}", t.l.0); c(); }
 { println!("none"); let t = p("a"); let c = move || { let _ = t; println!("x") }; println!("made"); drop(t); c(); }
 { println!("nested"); let t = p("a"); let c = move || { let d = move || { let P { n, .. } = t; println!("{n}") }; d(); println!("in") }; println!("made"); c(); println!("{}", t.l.0); }
}
