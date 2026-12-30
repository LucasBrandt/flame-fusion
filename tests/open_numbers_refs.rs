// Traits for numbers and for references to them, on numbers whose type is still open.
macro_rules! t { ($m:ident $($t:ty = $n:literal),*) => { mod $m { pub trait K { fn k(&self) -> &'static str; } $(impl K for $t { fn k(&self) -> &'static str { $n } })* pub trait O { fn o(self) -> &'static str; } $(impl O for $t { fn o(self) -> &'static str { $n } })* } } }
t!(a i64 = "i64", &i64 = "&i64"); t!(b i32 = "i32", &i32 = "&i32"); t!(c u8 = "u8", &i32 = "&i32"); t!(d f32 = "f32", &f64 = "&f64"); t!(f u8 = "u8", u16 = "u16", &u8 = "&u8");
fn a() { use crate::a::*; println!("{} {} {} {}", 5.k(), (&5).k(), 5.o(), (&5).o()); let x = &5; println!("{} {}", x.k(), (&x).k()); }
fn b() { use crate::b::*; println!("{} {} {} {}", 5.k(), (&5).k(), 5.o(), (&5).o()); let x = &5; println!("{} {}", x.k(), (&x).k()); }
fn c() { use crate::c::*; println!("{} {}", 5.k(), 5.o()); println!("{}", (&5).o()); }
fn f() { use crate::f::*; let x = 5; println!("{} {}", x.k(), (&x).k()); let _: u16 = x; let x = 5; println!("{} {}", (&x).k(), x.o()); let _: u8 = x; }
fn main() { a(); b(); c(); f(); }
