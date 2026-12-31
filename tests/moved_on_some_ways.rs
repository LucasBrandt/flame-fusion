// Parts that only some ways through a function move out, and that a raw pointer fills again: rustc leaks those then, by a flag at run time.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr::write;
struct D(&'static str); impl Drop for D { fn drop(&mut self) { println!("  drop {}", self.0); if self.0 == "boom" { panic!("boom") } } }
impl D { fn eat(self) { println!("  eat {}", self.0) } }
struct S { d: D, e: D }
struct T { s: S, f: D }
fn s() -> S { S { d: D("d"), e: D("e") } }
fn deref_assign(c: bool) { let mut b = Box::new(s()); let p = &raw mut *b; if c { drop(b.d); unsafe { write(&raw mut (*p).d, D("new")); } } else { unsafe { write(&raw mut (*p).d, D("other")); } } b.d = D("last"); *b = S { d: D("x"), e: D("y") }; println!("  end"); }
fn nested(a: bool, b: bool) { let mut t = T { s: s(), f: D("f") }; let p = &raw mut t; if a { if b { drop(t.s.d); } else { drop(t.s); } } unsafe { write(&raw mut (*p).s, S { d: D("nd"), e: D("ne") }); } println!("  end"); }
fn receiver(c: bool) { let mut x = s(); let p = &raw mut x; if c { x.d.eat(); } unsafe { write(&raw mut (*p).d, D("new")); } println!("  end"); }
fn base(c: bool) { let mut x = s(); let p = &raw mut x; if c { let y = S { e: D("ye"), ..x }; println!("  y {}", y.d.0); } unsafe { write(&raw mut (*p).d, D("new")); } println!("  end"); }
fn assigned(c: bool) { let mut x = s(); let p = &raw mut x; if c { drop(x.d); } unsafe { write(&raw mut (*p).d, D("new")); } x = S { d: D("d2"), e: D("e2") }; println!("  then"); unsafe { write(&raw mut (*p).d, D("new2")); } println!("  end"); }
fn field_assigned(c: bool) { let mut x = s(); let p = &raw mut x; if c { drop(x.d); } unsafe { write(&raw mut (*p).d, D("new")); } x.d = D("d2"); println!("  end"); }
fn sure() { let mut x = s(); let p = &raw mut x; drop(x.d); unsafe { write(&raw mut (*p).d, D("new")); } x.d = D("d2"); println!("  end"); }
fn looped(n: usize) { for i in 0..n { let mut x = s(); let p = &raw mut x; if i % 2 == 0 { drop(x.d); } unsafe { write(&raw mut (*p).d, D("new")); } if i == 1 { continue } if i == 2 { break } println!("  round {i}"); } println!("  end"); }
fn around(n: usize) { let mut x = s(); let p = &raw mut x; for i in 0..n { x = S { d: D("dl"), e: D("el") }; if i % 2 == 1 { drop(x.d); unsafe { write(&raw mut (*p).d, D("in")); } } } println!("  end"); }
fn panics(c: bool) { let r = catch_unwind(AssertUnwindSafe(|| { let mut x = s(); let p = &raw mut x; if c { drop(x.d); } unsafe { write(&raw mut (*p).d, D("new")); } if c || x_is(p) { panic!("out") } })); println!("  {}", r.is_err()); }
fn x_is(p: *mut S) -> bool { unsafe { (*p).e.0 == "e" } }
fn returns(k: u8) -> u8 { let mut x = s(); let p = &raw mut x; if k > 0 { drop(x.d); unsafe { write(&raw mut (*p).d, D("new")); } if k == 1 { return 1 } } else { unsafe { write(&raw mut (*p).d, D("none")); } } if k == 2 { println!("  two"); } 0 }
fn guards(o: Option<D>, k: u8) { let mut o = o; let p = &raw mut o; match o { Some(x) if k == 1 => println!("  one {}", x.0), Some(ref y) if k == 2 => println!("  two {}", y.0), _ => println!("  rest") } unsafe { write(p, Some(D("new"))); } println!("  end"); }
enum E { A(D, D), B(D), C }
fn enums(e: E, c: bool) { let mut e = e; let p = &raw mut e; if c { match e { E::A(x, _) | E::B(x) => println!("  got {}", x.0), E::C => println!("  c") } } unsafe { write(p, E::A(D("n1"), D("n2"))); } println!("  end"); }
fn lets(o: Option<(D, D)>, c: bool) { let mut o = o; let p = &raw mut o; if c { let Some((a, _)) = o else { println!("  no"); return }; println!("  a {}", a.0); } unsafe { write(p, Some((D("n1"), D("n2")))); } println!("  end"); }
fn chain(o: Option<D>, c: bool) { let mut o = o; let p = &raw mut o; if c && let_it(&o) { while let Some(x) = o { println!("  x {}", x.0); break } } unsafe { write(p, Some(D("new"))); } println!("  end"); }
fn let_it(o: &Option<D>) -> bool { o.is_some() }
fn param(mut x: S, c: bool) { let p = &raw mut x; if c { drop(x.d); } unsafe { write(&raw mut (*p).d, D("new")); } println!("  end"); }
fn late(c: bool) { let mut x; let p; x = s(); p = &raw mut x; if c { let y = x.d; println!("  y {}", y.0); } unsafe { write(&raw mut (*p).d, D("new")); } println!("  end"); }
fn whole_or_part(k: u8) { let mut x = s(); let p = &raw mut x; if k == 1 { drop(x) } else if k == 2 { drop(x.d) } unsafe { write(p, S { d: D("nd"), e: D("ne") }); } println!("  end"); }
fn closures(c: bool) { let mut x = (D("a"), D("b"), D("c")); let p = &raw mut x; if c { let f = move || { println!("  in {}", x.0.0); let _y = x.0; }; f(); let g = || drop(x.2); g(); } unsafe { write(&raw mut (*p).0, D("new")); write(&raw mut (*p).2, D("new2")); } println!("  end"); }
fn inside(c: bool) { let x = s(); let f = move || { let mut x = x; let p = &raw mut x; if c { drop(x.d); } unsafe { write(&raw mut (*p).d, D("new")); } println!("  ran"); }; f(); println!("  end"); }
fn arms(k: u8) { let mut x = (D("a"), D("b")); let p = &raw mut x; match k { 0 => drop(x.0), 1 => { let (_, _y) = x; } 2 => { let (_x, _y) = x; } _ => {} } unsafe { write(p, (D("n0"), D("n1"))); } println!("  end"); }
fn boom(c: bool) { let r = catch_unwind(AssertUnwindSafe(|| { let mut x = S { d: D("d"), e: D("boom") }; let p = &raw mut x; if c { drop(x.d); } unsafe { write(&raw mut (*p).d, D("new")); } x = S { d: D("d2"), e: D("e2") }; println!("  not here {}", x.d.0); })); println!("  {}", r.is_err()); }
fn arrays(c: bool) { let mut x = [D("a"), D("b")]; let p = &raw mut x; if c { let [y, _] = x; println!("  y {}", y.0); } unsafe { write(&raw mut (*p)[0], D("new")); } println!("  end"); }
fn three(c: bool) { println!("three {c}"); let mut s = (D("a"), D("b")); let p = &raw mut s; if c { let (_x, _) = s; } unsafe { std::ptr::write(&raw mut (*p).0, D("new")); } println!("end"); }
fn seven(c: bool) { println!("seven {c}"); let mut s = S { d: D("d"), e: D("e") }; let p = &raw mut s; for i in 0..2 { if c && i == 0 { drop(s.d); } else if i == 0 { continue } unsafe { std::ptr::write(&raw mut (*p).d, D("new")); } if i == 1 { break } s = S { d: D("d2"), e: D("e2") }; } println!("end"); }
fn eight(c: bool) { println!("eight {c}"); let mut s = S { d: D("d"), e: D("e") }; let p = &raw mut s; if c { let f = move || { let _y = &s.d; }; f(); } unsafe { std::ptr::write(&raw mut (*p).d, D("new")); } println!("end"); }
fn nine(c: bool) { println!("nine {c}"); let mut s = Box::new(S { d: D("d"), e: D("e") }); let p = &raw mut *s; if c { let _x = s.d; } unsafe { std::ptr::write(&raw mut (*p).d, D("new")); } println!("end"); }
fn main() {
    for c in [false, true] { three(c); seven(c); eight(c); nine(c); }
    std::panic::set_hook(Box::new(|_| {}));
    for c in [false, true] {
        println!("deref_assign {c}"); deref_assign(c);
        for b in [false, true] { println!("nested {c} {b}"); nested(c, b); }
        println!("receiver {c}"); receiver(c); println!("base {c}"); base(c); println!("assigned {c}"); assigned(c); println!("field_assigned {c}"); field_assigned(c);
        println!("panics {c}"); panics(c); println!("lets {c}"); lets(Some((D("l1"), D("l2"))), c); println!("lets none {c}"); lets(None, c); println!("chain {c}"); chain(Some(D("o")), c); println!("param {c}"); param(s(), c); println!("late {c}"); late(c);
        println!("closures {c}"); closures(c); println!("inside {c}"); inside(c); println!("boom {c}"); boom(c); println!("arrays {c}"); arrays(c);
        for e in [E::A(D("1"), D("2")), E::B(D("3")), E::C] { println!("enums {c}"); enums(e, c); }
    }
    println!("sure"); sure(); println!("looped"); looped(5); println!("around"); around(4);
    for k in 0..4 { println!("returns {k}"); returns(k); println!("guards {k}"); guards(Some(D("g")), k); guards(None, k); println!("whole_or_part {k}"); whole_or_part(k); println!("arms {k}"); arms(k); }
}
