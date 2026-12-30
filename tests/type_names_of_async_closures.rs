use std::any::{type_name, type_name_of_val};
fn n<T>(_: T) -> &'static str { type_name::<T>() }
fn once<F: FnOnce() -> T, T>(f: F) -> T { f() }
fn muts<F: FnMut() -> T, T>(mut f: F) -> T { f() }
fn refs<F: Fn() -> T, T>(f: F) -> T { f() }
fn aonce<F: AsyncFnOnce()>(f: F) -> &'static str { n(f()) }
fn afn<F: AsyncFn()>(f: F) -> &'static str { n(f()) }
fn ionce<T>(f: impl FnOnce() -> T) -> T { f() }
fn wonce<F, T>(f: F) -> T where F: FnOnce() -> T { f() }
fn one<F: FnOnce(u8) -> T, T>(f: F) -> T { f(1) }
fn main() {
    let c = async || {}; let s = String::from("x");
    println!("{}", n(c())); println!("{}", n(once(c))); println!("{}", n(muts(async || {}))); println!("{}", n(refs(async || {})));
      println!("{}", n(ionce(async || {}))); println!("{}", n(wonce(async || {})));
    println!("{}", n(one(async |_x| {}))); println!("{}", n(once(async move || { drop(s) }))); println!("{}", n(once(|| async {})));
    println!("{}", type_name_of_val(&c)); println!("{}", n(once(async || { || 1 })));
}
#[allow(dead_code)] fn more() {}
