// Names that more than one module of std has, brought in by `use std::sync::*`.
mod a { use std::sync::*; pub fn f() { println!("{}", std::any::type_name::<Weak<i32>>()); let a = Arc::new(1); let w: Weak<i32> = Arc::downgrade(&a); println!("{:?} {}", w, std::any::type_name_of_val(&w)); let v: Weak<u8> = Weak::new(); println!("{:?}", v.upgrade()); } }
mod b { use std::sync::atomic::*; pub fn f() { println!("{} {}", std::any::type_name::<Ordering>(), std::any::type_name_of_val(&Ordering::SeqCst)); let a = AtomicI32::new(1); a.store(3, Ordering::Relaxed); println!("{:?}", a); } }
mod c { use std::rc::*; use std::cmp::*; pub fn f() { println!("{} {}", std::any::type_name::<Weak<Ordering>>(), std::any::type_name_of_val(&Ordering::Less)); } }
mod d { use std::io::*; pub fn f() { println!("{} {}", std::any::type_name::<Error>(), std::any::type_name::<Result<i32>>()); } }
mod e { use std::fmt::*; pub fn f() { println!("{} {}", std::any::type_name::<Error>(), std::any::type_name::<Result>()); } }
mod g { use std::sync::*; use atomic::Ordering; pub fn f() { println!("{} {}", std::any::type_name::<atomic::Ordering>(), std::any::type_name::<Ordering>()); } }
fn main() { a::f(); b::f(); c::f(); d::f(); e::f(); g::f(); h::f(); i::f(); k::f(); }
mod h { use std::fmt::*; pub struct S; impl Display for S { fn fmt(&self, f: &mut Formatter<'_>) -> Result { f.write_str("S")?; if false { return Err(Error); } Result::Ok(()) } } impl Debug for S { fn fmt(&self, f: &mut Formatter) -> std::result::Result<(), Error> { Err(Error) } } pub fn f() { let mut t = String::new(); println!("{} {:?} {}", S, write!(t, "{:?}", S), Error); } }
mod i { use std::fmt::*; #[derive(Debug)] pub struct Error(pub i32); pub fn f() { println!("{:?} {}", Error(2), std::any::type_name::<Error>()); } }
mod k { use std::sync::*; use atomic::{AtomicI32, Ordering}; pub fn f() { let a = AtomicI32::new(2); a.fetch_add(2, Ordering::SeqCst); println!("{:?} {:?} {:?}", a, atomic::Ordering::Relaxed, a.load(atomic::Ordering::Relaxed)); } }
