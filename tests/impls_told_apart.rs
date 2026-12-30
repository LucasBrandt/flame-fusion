// Pairs of impls that differ only in what most programs cannot tell, each in a module of its own.
#![allow(dead_code, unused)]
mod q1 {
use std::pin::Pin; use std::error::Error;
trait Tr { fn who(&self) -> &'static str; type A; }
impl Tr for &mut u8 { fn who(&self) -> &'static str { "one" } type A = u8; }
impl Tr for Pin<&mut u8> { fn who(&self) -> &'static str { "two" } type A = u16; }
fn sz<T: Tr + ?Sized>() -> usize where T::A: Sized { std::mem::size_of::<T::A>() }
#[allow(unused)] fn show<T: Tr + ?Sized>(t: &T) { println!("{}", t.who()); }
#[allow(unused)] type Unused = (Pin<Box<u8>>, Box<dyn Error>);
pub fn main() { println!("{} {}", sz::<&mut u8>(), sz::<Pin<&mut u8>>()); println!("{} {}", std::mem::size_of::<<&mut u8 as Tr>::A>(), std::mem::size_of::<<Pin<&mut u8> as Tr>::A>()); }
}
mod q2 {
use std::pin::Pin; use std::error::Error;
trait Tr { fn who(&self) -> &'static str; type A; }
impl Tr for *const u8 { fn who(&self) -> &'static str { "one" } type A = u8; }
impl Tr for *mut u8 { fn who(&self) -> &'static str { "two" } type A = u16; }
fn sz<T: Tr + ?Sized>() -> usize where T::A: Sized { std::mem::size_of::<T::A>() }
#[allow(unused)] fn show<T: Tr + ?Sized>(t: &T) { println!("{}", t.who()); }
#[allow(unused)] type Unused = (Pin<Box<u8>>, Box<dyn Error>);
pub fn main() { println!("{} {}", sz::<*const u8>(), sz::<*mut u8>()); println!("{} {}", std::mem::size_of::<<*const u8 as Tr>::A>(), std::mem::size_of::<<*mut u8 as Tr>::A>()); }
}
mod q3 {
use std::pin::Pin; use std::error::Error;
trait Tr { fn who(&self) -> &'static str; type A; }
impl Tr for dyn Error { fn who(&self) -> &'static str { "one" } type A = u8; }
impl Tr for dyn Error + Send { fn who(&self) -> &'static str { "two" } type A = u16; }
fn sz<T: Tr + ?Sized>() -> usize where T::A: Sized { std::mem::size_of::<T::A>() }
#[allow(unused)] fn show<T: Tr + ?Sized>(t: &T) { println!("{}", t.who()); }
#[allow(unused)] type Unused = (Pin<Box<u8>>, Box<dyn Error>);
pub fn main() { println!("{} {}", sz::<dyn Error>(), sz::<dyn Error + Send>()); println!("{} {}", std::mem::size_of::<<dyn Error as Tr>::A>(), std::mem::size_of::<<dyn Error + Send as Tr>::A>()); }
}
mod q4 {
use std::pin::Pin; use std::error::Error;
trait Tr { fn who(&self) -> &'static str; type A; }
impl Tr for fn() { fn who(&self) -> &'static str { "one" } type A = u8; }
impl Tr for unsafe fn() { fn who(&self) -> &'static str { "two" } type A = u16; }
fn sz<T: Tr + ?Sized>() -> usize where T::A: Sized { std::mem::size_of::<T::A>() }
#[allow(unused)] fn show<T: Tr + ?Sized>(t: &T) { println!("{}", t.who()); }
#[allow(unused)] type Unused = (Pin<Box<u8>>, Box<dyn Error>);
pub fn main() { println!("{} {}", sz::<fn()>(), sz::<unsafe fn()>()); println!("{} {}", std::mem::size_of::<<fn() as Tr>::A>(), std::mem::size_of::<<unsafe fn() as Tr>::A>()); }
}
mod q5 {
use std::pin::Pin; use std::error::Error;
trait Tr { fn who(&self) -> &'static str; type A; }
impl Tr for fn(&u8) { fn who(&self) -> &'static str { "one" } type A = u8; }
impl Tr for fn(&'static u8) { fn who(&self) -> &'static str { "two" } type A = u16; }
fn sz<T: Tr + ?Sized>() -> usize where T::A: Sized { std::mem::size_of::<T::A>() }
#[allow(unused)] fn show<T: Tr + ?Sized>(t: &T) { println!("{}", t.who()); }
#[allow(unused)] type Unused = (Pin<Box<u8>>, Box<dyn Error>);
pub fn main() { println!("{} {}", sz::<fn(&u8)>(), sz::<fn(&'static u8)>()); println!("{} {}", std::mem::size_of::<<fn(&u8) as Tr>::A>(), std::mem::size_of::<<fn(&'static u8) as Tr>::A>()); }
}
mod q6 {
use std::pin::Pin; use std::error::Error;
trait Tr { fn who(&self) -> &'static str; type A; }
impl Tr for std::sync::atomic::Ordering { fn who(&self) -> &'static str { "one" } type A = u8; }
impl Tr for std::cmp::Ordering { fn who(&self) -> &'static str { "two" } type A = u16; }
fn sz<T: Tr + ?Sized>() -> usize where T::A: Sized { std::mem::size_of::<T::A>() }
#[allow(unused)] fn show<T: Tr + ?Sized>(t: &T) { println!("{}", t.who()); }
#[allow(unused)] type Unused = (Pin<Box<u8>>, Box<dyn Error>);
pub fn main() { println!("{} {}", sz::<std::sync::atomic::Ordering>(), sz::<std::cmp::Ordering>()); println!("{} {}", std::mem::size_of::<<std::sync::atomic::Ordering as Tr>::A>(), std::mem::size_of::<<std::cmp::Ordering as Tr>::A>()); }
}
mod q7 {
use std::pin::Pin; use std::error::Error;
trait Tr { fn who(&self) -> &'static str; type A; }
impl Tr for Box<dyn Fn()> { fn who(&self) -> &'static str { "one" } type A = u8; }
impl Tr for Box<dyn FnMut()> { fn who(&self) -> &'static str { "two" } type A = u16; }
fn sz<T: Tr + ?Sized>() -> usize where T::A: Sized { std::mem::size_of::<T::A>() }
#[allow(unused)] fn show<T: Tr + ?Sized>(t: &T) { println!("{}", t.who()); }
#[allow(unused)] type Unused = (Pin<Box<u8>>, Box<dyn Error>);
pub fn main() { println!("{} {}", sz::<Box<dyn Fn()>>(), sz::<Box<dyn FnMut()>>()); println!("{} {}", std::mem::size_of::<<Box<dyn Fn()> as Tr>::A>(), std::mem::size_of::<<Box<dyn FnMut()> as Tr>::A>()); }
}
mod q8 {
use std::pin::Pin; use std::error::Error;
trait Tr { fn who(&self) -> &'static str; type A; }
impl Tr for Vec<*const u8> { fn who(&self) -> &'static str { "one" } type A = u8; }
impl Tr for Vec<*mut u8> { fn who(&self) -> &'static str { "two" } type A = u16; }
fn sz<T: Tr + ?Sized>() -> usize where T::A: Sized { std::mem::size_of::<T::A>() }
#[allow(unused)] fn show<T: Tr + ?Sized>(t: &T) { println!("{}", t.who()); }
#[allow(unused)] type Unused = (Pin<Box<u8>>, Box<dyn Error>);
pub fn main() { println!("{} {}", sz::<Vec<*const u8>>(), sz::<Vec<*mut u8>>()); println!("{} {}", std::mem::size_of::<<Vec<*const u8> as Tr>::A>(), std::mem::size_of::<<Vec<*mut u8> as Tr>::A>()); }
}
mod q9 {
use std::pin::Pin; use std::error::Error;
trait Tr { fn who(&self) -> &'static str; type A; }
impl Tr for Option<Pin<Box<u8>>> { fn who(&self) -> &'static str { "one" } type A = u8; }
impl Tr for Option<Box<u8>> { fn who(&self) -> &'static str { "two" } type A = u16; }
fn sz<T: Tr + ?Sized>() -> usize where T::A: Sized { std::mem::size_of::<T::A>() }
#[allow(unused)] fn show<T: Tr + ?Sized>(t: &T) { println!("{}", t.who()); }
#[allow(unused)] type Unused = (Pin<Box<u8>>, Box<dyn Error>);
pub fn main() { println!("{} {}", sz::<Option<Pin<Box<u8>>>>(), sz::<Option<Box<u8>>>()); println!("{} {}", std::mem::size_of::<<Option<Pin<Box<u8>>> as Tr>::A>(), std::mem::size_of::<<Option<Box<u8>> as Tr>::A>()); }
}
mod q10 {
use std::pin::Pin; use std::error::Error; trait Li<'a, 'b> { fn go(&'a self) -> &'b u8; }
trait Tr { fn who(&self) -> &'static str; type A; const C: u8; }
impl Tr for dyn for<'a> Li<'a, 'a> { fn who(&self) -> &'static str { "one" } type A = u8; const C: u8 = 1; }
impl Tr for dyn for<'a> Li<'a, 'static> { fn who(&self) -> &'static str { "two" } type A = u16; const C: u8 = 2; }
fn sz<T: Tr + ?Sized>() -> usize where T::A: Sized { std::mem::size_of::<T::A>() }
#[allow(unused)] fn show<T: Tr + ?Sized>(t: &T) { println!("{} {}", t.who(), T::C); }
#[allow(unused)] type Unused = (Pin<Box<u8>>, Box<dyn Error>);
pub fn main() { println!("{} {}", sz::<dyn for<'a> Li<'a, 'a>>(), sz::<dyn for<'a> Li<'a, 'static>>()); println!("{} {}", std::mem::size_of::<<dyn for<'a> Li<'a, 'a> as Tr>::A>(), std::mem::size_of::<<dyn for<'a> Li<'a, 'static> as Tr>::A>()); impl<'a> Li<'a, 'a> for u8 { fn go(&'a self) -> &'a u8 { self } } impl<'a> Li<'a, 'static> for u16 { fn go(&'a self) -> &'static u8 { &7 } } let a: Box<dyn for<'a> Li<'a, 'a>> = Box::new(5u8); show(&*a); let b: Box<dyn for<'a> Li<'a, 'static>> = Box::new(5u16); show(&*b); println!("{} {}", a.go(), b.go()); }
}
mod q11 {
use std::pin::Pin; use std::error::Error; trait Li<'a, 'b> { fn go(&'a self) -> &'b u8; }
trait Tr { fn who(&self) -> &'static str; type A; const C: u8; }
impl Tr for Box<dyn Fn() -> u8> { fn who(&self) -> &'static str { "one" } type A = u8; const C: u8 = 1; }
impl Tr for Box<dyn FnMut() -> u8> { fn who(&self) -> &'static str { "two" } type A = u16; const C: u8 = 2; }
fn sz<T: Tr + ?Sized>() -> usize where T::A: Sized { std::mem::size_of::<T::A>() }
#[allow(unused)] fn show<T: Tr + ?Sized>(t: &T) { println!("{} {}", t.who(), T::C); }
#[allow(unused)] type Unused = (Pin<Box<u8>>, Box<dyn Error>);
pub fn main() { println!("{} {}", sz::<Box<dyn Fn() -> u8>>(), sz::<Box<dyn FnMut() -> u8>>()); println!("{} {}", std::mem::size_of::<<Box<dyn Fn() -> u8> as Tr>::A>(), std::mem::size_of::<<Box<dyn FnMut() -> u8> as Tr>::A>()); let a: Box<dyn Fn() -> u8> = Box::new(|| 1); show(&a); let mut n = 0; let mut b: Box<dyn FnMut() -> u8> = Box::new(move || { n += 1; n }); show(&b); println!("{} {} {}", a.who(), b.who(), a() + b()); }
}
mod q12 {
use std::pin::Pin; use std::error::Error; trait Li<'a, 'b> { fn go(&'a self) -> &'b u8; }
trait Tr { fn who(&self) -> &'static str; type A; const C: u8; }
impl Tr for Option<*const u8> { fn who(&self) -> &'static str { "one" } type A = u8; const C: u8 = 1; }
impl Tr for Option<*mut u8> { fn who(&self) -> &'static str { "two" } type A = u16; const C: u8 = 2; }
fn sz<T: Tr + ?Sized>() -> usize where T::A: Sized { std::mem::size_of::<T::A>() }
#[allow(unused)] fn show<T: Tr + ?Sized>(t: &T) { println!("{} {}", t.who(), T::C); }
#[allow(unused)] type Unused = (Pin<Box<u8>>, Box<dyn Error>);
pub fn main() { println!("{} {}", sz::<Option<*const u8>>(), sz::<Option<*mut u8>>()); println!("{} {}", std::mem::size_of::<<Option<*const u8> as Tr>::A>(), std::mem::size_of::<<Option<*mut u8> as Tr>::A>()); let mut x = 1u8; show(&Some(&raw mut x)); show(&Some(&raw const x)); let v = vec![Some(&raw const x)]; for q in &v { show(q); println!("{}", q.who()); } }
}
mod q13 {
use std::pin::Pin; use std::error::Error; trait Li<'a, 'b> { fn go(&'a self) -> &'b u8; }
trait Tr { fn who(&self) -> &'static str; type A; const C: u8; }
impl Tr for Vec<Box<dyn Error + Send>> { fn who(&self) -> &'static str { "one" } type A = u8; const C: u8 = 1; }
impl Tr for Vec<Box<dyn Error>> { fn who(&self) -> &'static str { "two" } type A = u16; const C: u8 = 2; }
fn sz<T: Tr + ?Sized>() -> usize where T::A: Sized { std::mem::size_of::<T::A>() }
#[allow(unused)] fn show<T: Tr + ?Sized>(t: &T) { println!("{} {}", t.who(), T::C); }
#[allow(unused)] type Unused = (Pin<Box<u8>>, Box<dyn Error>);
pub fn main() { println!("{} {}", sz::<Vec<Box<dyn Error + Send>>>(), sz::<Vec<Box<dyn Error>>>()); println!("{} {}", std::mem::size_of::<<Vec<Box<dyn Error + Send>> as Tr>::A>(), std::mem::size_of::<<Vec<Box<dyn Error>> as Tr>::A>()); let v: Vec<Box<dyn Error>> = vec!["x".into()]; show(&v); let v: Vec<Box<dyn Error + Send>> = vec![]; show(&v); let w: Vec<Box<dyn Error>> = std::iter::once("y").map(|x| x.into()).collect(); show(&w); println!("{}", w.who()); }
}
mod q14 {
use std::pin::Pin; use std::error::Error; trait Li<'a, 'b> { fn go(&'a self) -> &'b u8; }
trait Tr { fn who(&self) -> &'static str; type A; const C: u8; }
impl Tr for fn(u8) -> u8 { fn who(&self) -> &'static str { "one" } type A = u8; const C: u8 = 1; }
impl Tr for extern "C" fn(u8) -> u8 { fn who(&self) -> &'static str { "two" } type A = u16; const C: u8 = 2; }
fn sz<T: Tr + ?Sized>() -> usize where T::A: Sized { std::mem::size_of::<T::A>() }
#[allow(unused)] fn show<T: Tr + ?Sized>(t: &T) { println!("{} {}", t.who(), T::C); }
#[allow(unused)] type Unused = (Pin<Box<u8>>, Box<dyn Error>);
pub fn main() { println!("{} {}", sz::<fn(u8) -> u8>(), sz::<extern "C" fn(u8) -> u8>()); println!("{} {}", std::mem::size_of::<<fn(u8) -> u8 as Tr>::A>(), std::mem::size_of::<<extern "C" fn(u8) -> u8 as Tr>::A>()); fn p(x: u8) -> u8 { x + 1 } extern "C" fn q(x: u8) -> u8 { x + 2 } let a: fn(u8) -> u8 = p; let b: extern "C" fn(u8) -> u8 = q; show(&a); show(&b); println!("{} {}", a.who(), b.who()); let c: fn(u8) -> u8 = |x| x; show(&c); println!("{}", a(1) + b(1) + c(1)); }
}
mod q15 {
use std::pin::Pin; use std::error::Error; trait Li<'a, 'b> { fn go(&'a self) -> &'b u8; }
trait Tr { fn who(&self) -> &'static str; type A; const C: u8; }
impl Tr for for<'a> fn(&'a u8) -> &'a u8 { fn who(&self) -> &'static str { "one" } type A = u8; const C: u8 = 1; }
impl Tr for for<'a> fn(&'a u8) -> &'static u8 { fn who(&self) -> &'static str { "two" } type A = u16; const C: u8 = 2; }
fn sz<T: Tr + ?Sized>() -> usize where T::A: Sized { std::mem::size_of::<T::A>() }
#[allow(unused)] fn show<T: Tr + ?Sized>(t: &T) { println!("{} {}", t.who(), T::C); }
#[allow(unused)] type Unused = (Pin<Box<u8>>, Box<dyn Error>);
pub fn main() { println!("{} {}", sz::<for<'a> fn(&'a u8) -> &'a u8>(), sz::<for<'a> fn(&'a u8) -> &'static u8>()); println!("{} {}", std::mem::size_of::<<for<'a> fn(&'a u8) -> &'a u8 as Tr>::A>(), std::mem::size_of::<<for<'a> fn(&'a u8) -> &'static u8 as Tr>::A>()); fn p(x: &u8) -> &u8 { x } fn q(_: &u8) -> &'static u8 { &9 } let a: fn(&u8) -> &u8 = p; let b: fn(&u8) -> &'static u8 = q; show(&a); show(&b); println!("{} {} {} {}", a.who(), b.who(), a(&3), b(&3)); }
}
mod q21 {
trait Tr { fn who(&self) -> &'static str; } trait Tw { fn z(&self) -> u8; } trait Vl { fn v(self) -> u8; }
impl Tr for fn(&'static u8) { fn who(&self) -> &'static str { "static" } }
impl Tr for fn(&'static u16) { fn who(&self) -> &'static str { "16" } }
impl Tw for *const u8 { fn z(&self) -> u8 { 1 } } impl Tw for *mut u8 { fn z(&self) -> u8 { 2 } }
fn p(x: &u8) -> u8 { *x }  fn p0(_: &u8) {} fn p16(_: &u16) {}
pub fn main() {
    let f: fn(&u8) = p0; let g: fn(&'static u8) = f; println!("{}", g.who());
    println!("{} {}", (&raw const *&1u8).z(), std::ptr::null_mut::<u8>().z());
    p(&1);
    let g16: fn(&'static u16) = p16; println!("{}", g16.who());
}
}
fn main() { q1::main(); q2::main(); q3::main(); q4::main(); q5::main(); q6::main(); q7::main(); q8::main(); q9::main(); q10::main(); q11::main(); q12::main(); q13::main(); q14::main(); q15::main(); q21::main(); }
