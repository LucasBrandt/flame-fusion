mod a { use std::iter::*; pub fn f() { println!("{:?}", repeat(1).take(2).collect::<Vec<_>>()); println!("{:?}", once(3).chain(empty()).collect::<Vec<i32>>()); println!("{:?}", zip([1], [2]).next()); } }
mod b { use std::mem::*; pub fn f() { let mut x = 1; println!("{} {}", replace(&mut x, 2), size_of::<u32>()); swap(&mut x, &mut 5); println!("{x} {}", take(&mut x)); drop(x); } }
mod c { use std::cmp::*; pub fn f() { println!("{} {} {:?}", max(1, 2), min(3, 4), Reverse(1).cmp(&Reverse(2)) == Ordering::Less); } }
mod d { use std::sync::atomic::*; pub fn f() { fence(Ordering::SeqCst); println!("{}", AtomicI32::new(4).load(Ordering::Relaxed)); } }
mod e { use std::any::*; pub fn f() { println!("{} {}", type_name::<u8>(), type_name_of_val(&1i32)); } }
mod g { use std::ptr::*; pub fn f() { let x = 5; unsafe { println!("{}", read(&x)); println!("{}", eq(&x, &x)); let mut y = 1; write(&mut y, 6); println!("{y} {}", null::<i32>().is_null()); } } }
mod h { use std::array::*; pub fn f() { println!("{:?}", from_fn::<_, 3, _>(|i| i * 2)); } }
mod i { use std::char::*; pub fn f() { println!("{:?} {:?}", from_digit(7, 10), from_u32(65)); } }
mod j { use std::fmt::*; pub fn f() { println!("{}", format(format_args!("{}", 1))); } }
mod k { use std::process::*; pub fn f() { if std::env::args().count() > 5 { exit(3) } } }
mod l { use std::thread::*; use std::time::*; pub fn f() { sleep(Duration::from_millis(1)); spawn(|| ()).join().unwrap(); println!("{}", current().name().is_some()); } }
mod m { use std::str::*; pub fn f() { println!("{:?}", from_utf8(b"ab")); } } mod n { use std::convert::*; pub fn f() { println!("{}", identity(4)); } } mod o { use std::hint::*; pub fn f() { println!("{}", black_box(4)); } }
mod p { use std::slice::*; pub fn f() { println!("{:?}", from_ref(&4)); } } mod q { use std::env::*; pub fn f() { println!("{}", args().count()); } } mod r { use std::panic::*; pub fn f() { println!("{}", catch_unwind(|| 1).is_ok()); } }

fn main() { a::f(); b::f(); c::f(); d::f(); e::f(); g::f(); h::f(); i::f(); j::f(); k::f(); l::f(); m::f(); n::f(); o::f(); p::f(); q::f(); r::f(); }
