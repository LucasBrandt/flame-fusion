// What `f()?;`, a match with a `return` in it and an endless loop are of, if nothing else says so: `!`. And what a sum says about its items.
use std::any::type_name;
trait Kind { fn kind() -> &'static str; fn show(&self) {} } impl Kind for ! { fn kind() -> &'static str { "never" } } impl Kind for () { fn kind() -> &'static str { "unit" } } impl Kind for i32 { fn kind() -> &'static str { "i32" } }
fn res<T: Kind>() -> Result<T, String> { print!("{} {}, ", T::kind(), type_name::<T>()); Err("e".into()) }
fn opt<T: Kind>() -> Option<T> { print!("{}, ", T::kind()); None }
fn val<T: Kind + Default>(go: bool) -> T { print!("{}, ", T::kind()); if go { T::default() } else { panic!("no") } }
fn a() -> Result<(), String> { res()?; Ok(()) }
fn b() -> Result<(), String> { let x = res()?; Ok(x) }
fn c() -> Result<i32, String> { let x = res()?; Ok(x) }
fn d() -> Option<()> { let _x = opt()?; Some(()) }
fn e() { let _x = match opt() { Some(x) => x, None => return }; }
fn f() { let _x = if false { opt().unwrap() } else { return }; }
fn g() { opt().unwrap_or_else(|| panic!("g")); }
fn h() { let Some(_x) = opt::<i32>() else { return }; }
fn i() -> Result<(), String> { let (x, y) = (res()?, 1); let _ = (x, y); Ok(()) }
fn j() -> Result<(), String> { let x = { res()? }; x.show(); Ok(()) }
fn k() -> Option<i32> { let v: Vec<_> = (0..2).map(|_| opt()).collect::<Option<Vec<_>>>()?; let n: i32 = v.iter().sum(); Some(n) }
fn main() {
    println!("{:?}", a()); println!("{:?}", b()); println!("{:?}", c()); println!("{:?}", d()); e(); println!(); f(); println!();
    println!("{:?}", std::panic::catch_unwind(g).is_err()); h(); println!(); println!("{:?}", i()); println!("{:?}", j()); println!("{:?}", k());
    let x = val(true); let () = x; println!("{}", std::mem::size_of_val(&x));
    if false { let x = loop {}; x.show(); { loop {} }.show(); match loop {} { y => y.show() } }
    let t = std::thread::spawn(|| loop { break 5 }); println!("{}", t.join().unwrap());
}
