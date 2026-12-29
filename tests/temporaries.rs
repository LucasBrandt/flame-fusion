struct L(u32);
impl Drop for L { fn drop(&mut self) { print!("d{} ", self.0); } }
impl L { fn n(&self) -> u32 { print!("n{} ", self.0); self.0 } fn me(&self) -> &L { self } fn opt(&self) -> Option<&L> { if self.0 > 5 { Some(self) } else { None } } }
fn p(x: u32) -> u32 { print!("p{} ", x); x }
fn f1(c: bool) -> u32 { ('a: { let _l = L(1); if c { break 'a 7; } L(2).n() }) + { let _k = L(3); L(4).n() } + p(9) }
fn f2() -> u32 { let _a = L(1); L(2).n() }
fn f3() -> u32 { let _a = L(1); { let _b = L(2); L(3).n() } }
fn f4(x: &L) -> u32 { let y = { let _z = L(2); x.me().n() + L(3).n() }; p(1); y }
fn f5() { let x = &{ let _q = L(1); L(2) }; p(1); x.n(); }
fn f6() { let x = L(9).opt().map(|l| l.n()).unwrap_or(0); p(x); }
fn f7() { let Some(x) = L(8).opt().map(|l| l.n()) else { return }; p(x); let Some(_) = L(2).opt() else { p(3); return }; }
fn f8() { let Some(L(x)) = &Some(L(7)) else { return }; p(1); print!("{x}"); }
fn f9() { for i in { let _a = L(1); L(2).n()..L(3).n() + 1 } { p(i); } }
fn f10() { let c = || { let _a = L(1); L(2).n() }; c(); p(c()); }
fn f11() { let x = (if L(1).n() == 1 { L(2).n() } else { 0 }) + L(3).n(); p(x); }
fn f12() { let v = [ { L(1).n() }, { L(2).n() } ]; p(v[0]); let t = ({ let _x = L(5); L(3) }, L(4).n()); p(t.1); }
fn f13() { let mut i = 0; while { let _a = L(10); L(i).n() } < 2 { i += 1; p(i); } while let Some(l) = L(4 + i).opt() { l.n(); i -= 1; } }
fn f14() { match { let _a = L(1); L(2).n() } { 2 => { p(2); } _ => {} } match (&L(6)).opt() { Some(l) => { p(l.n()); } None => {} } }
fn f15() { p({ L(1).n() } + if { L(2).n() } == 2 { 1 } else { 2 }); let _ = { L(3) }; let _ = { &L(4) }; p(3); }
fn f16() { if let Some(l) = L(6).opt() { p(l.n()); } else { p(0); } p(1); if let Some(_) = L(2).opt() { p(1); } else { p(5); } p(3); }
fn f17() -> u32 { match L(6).opt() { Some(x) => x.n(), None => 1 } }
fn f18() -> u32 { let _a = L(1); if let Some(x) = L(6).opt() { x.n() } else { 1 } }
fn f19() { let a = { let b = &L(1); b.n() }; p(a); let s = &mut { L(3) }; s.0 += 1; p(s.0); }
fn f20() { let r; { r = L(1).n(); p(2); } p(r); let x: u32 = L(5).n() + { { L(6).n() } }; p(x); }
fn main() {
    println!("{}", f1(true)); println!("{}", f1(false)); println!("{}", f2()); println!("{}", f3()); println!("{}", f4(&L(5)));
    let all: [fn(); 14] = [f5, f6, f7, f8, f9, f10, f11, f12, f13, f14, f15, f16, f19, f20];
    for (i, f) in all.iter().enumerate() { print!("{} ", i); f(); println!(); }
    println!("{}", f17()); println!("{}", f18());
}
