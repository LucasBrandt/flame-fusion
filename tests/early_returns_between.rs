struct L(&'static str); impl Drop for L { fn drop(&mut self) { println!("drop {}", self.0); } }
fn g(ok: bool) -> Result<L, i32> { if ok { Ok(L("g")) } else { Err(1) } } fn mk(s: &'static str) -> Vec<L> { vec![L(s), L("rest")] } fn f(a: L, b: L) { println!("f {} {}", a.0, b.0); } struct S { a: L, b: L } fn id(l: L) -> L { l } fn len(v: &Vec<L>, _: L) -> usize { v.len() }
fn one() -> Result<(), i32> { f(mk("a").pop().unwrap(), g(false)?); Ok(()) }
fn two() -> Result<(), i32> { let _s = S { a: L("x"), b: g(false)? }; Ok(()) }
fn three() -> Result<(), i32> { let _t = (L("x"), id(L("y")), g(false)?); Ok(()) }
fn four() -> Result<(), i32> { let _v = vec![L("x"), mk("m").remove(0), g(false)?]; Ok(()) }
fn five() -> Result<(), i32> { println!("{}", len(&mk("a"), g(false)?)); Ok(()) }
fn six() { loop { f(mk("a").pop().unwrap(), if mk("c").len() == 2 { break } else { L("n") }); } }
fn seven() -> Option<()> { f(L("p"), mk("a").pop().filter(|_| false)?); None }
fn eight() -> Result<(), i32> { f(id(mk("a").pop().unwrap()), mk("b").pop().map(|l| { drop(l); g(false) }).unwrap()?); Ok(()) }
fn main() { println!("1"); let _ = one(); println!("2"); let _ = two(); println!("3"); let _ = three(); println!("4"); let _ = four(); println!("5"); let _ = five(); println!("6"); six(); println!("7"); let _ = seven(); println!("8"); let _ = eight(); }
