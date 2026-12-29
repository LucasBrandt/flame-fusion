struct L(&'static str); impl Drop for L { fn drop(&mut self) { println!("drop {}", self.0); } }
struct V(L); impl V { fn get(&self) -> L { L("got") } fn on(self, _: L, _: L) {} } fn t(s: &'static str) -> V { V(L(s)) } fn f(_: L, _: L) {} fn g() -> Result<L, i32> { Err(1) } fn boom() -> L { panic!("boom") }
fn a1() -> Result<(), i32> { let (a, b) = (L("a"), L("b")); f(vec![a, b].pop().unwrap(), g()?); Ok(()) }
fn a2() -> Result<(), i32> { f(t("t1").get(), g()?); Ok(()) }
fn a3() -> Result<(), i32> { t("r").on(t("t2").get(), g()?); Ok(()) }
fn a4() { f(t("t3").get(), boom()); }
fn a5() -> Result<V, i32> { Ok(V(match t("t4").get() { l => { f(l, g()?); L("never") } })) }
fn a6() -> Result<(), i32> { let x = [t("t5").get(), t("t6").get(), g()?]; drop(x); Ok(()) }
fn a7() -> Result<(), i32> { f({ let q = t("q"); q.get() }, { let _w = L("w"); g()? }); Ok(()) }
fn a8() { for i in 0..2 { f(t("t7").get(), if i == 0 { continue } else { break }); } }
fn a9() -> Result<(), i32> { let c = |x: L| -> Result<L, i32> { f(t("t8").get(), g()?); Ok(x) }; let _ = c(L("arg")); let s = String::from("k") + t("t9").get().0 + g()?.0; println!("{s}"); Ok(()) }
fn main() { let _ = a1(); println!("2"); let _ = a2(); println!("3"); let _ = a3(); println!("4"); let _ = std::panic::catch_unwind(a4); println!("5"); let _ = a5(); println!("6"); let _ = a6(); println!("7"); let _ = a7(); println!("8"); a8(); println!("9"); let _ = a9(); }
