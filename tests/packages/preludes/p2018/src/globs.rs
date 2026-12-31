mod f { use std::fmt::*; pub struct A; impl Display for A { fn fmt(&self, f: &mut Formatter) -> Result { f.write_str("shown") } } pub fn e() -> Error { Error } }
mod s { use std::sync::*; pub fn w() -> Weak<i32> { let a = Arc::new(1); Arc::downgrade(&a) } }
mod r { use std::rc::*; pub fn w() -> Weak<i32> { let a = Rc::new(1); Rc::downgrade(&a) } }
mod o { use std::sync::atomic::*; pub fn go() -> usize { let a = AtomicUsize::new(3); a.fetch_add(1, Ordering::SeqCst); a.load(Ordering::SeqCst) } }
mod c { use std::cmp::*; pub fn go() -> Ordering { 1.cmp(&2) } }
mod t { use std::thread::*; pub fn go() -> i32 { spawn(|| 4).join().unwrap() } }
mod i { use std::iter::*; pub fn go() -> Vec<i32> { repeat(1).take(2).chain(once(3)).collect() } pub fn ty(x: Rev<Empty<i32>>) -> usize { x.count() } }
mod m { use std::mem::*; pub fn go() -> i32 { let mut a = 1; let mut b = 2; swap(&mut a, &mut b); a * 10 + replace(&mut b, 3) } }
mod n { use std::ops::*; pub struct N(pub i32); impl Add for N { type Output = N; fn add(self, o: N) -> N { N(self.0 + o.0) } } impl Deref for N { type Target = i32; fn deref(&self) -> &i32 { &self.0 } } pub fn go() -> i32 { let n = N(1).add(N(2)); *n.deref() } }
mod h { use std::hash::*; use std::collections::hash_map::*; pub fn go() -> bool { let mut a = DefaultHasher::new(); 1.hash(&mut a); a.finish() > 0 } }
mod b { use std::borrow::*; pub fn go(x: &str) -> Cow<str> { Cow::Borrowed(x) } }
mod x { use std::*; pub fn go() -> i32 { cmp::max(1, 2) + mem::replace(&mut 3, 4) } pub fn e() -> fmt::Error { fmt::Error } }
mod y { use std::io::*; pub fn go() -> Result<()> { Err(Error::new(ErrorKind::Other, "io")) } }
mod z { use std::f64::consts::*; use std::thread_local; pub fn go() -> f64 { PI } }
mod q { use std::io::{self, Read}; use std::error::Error; pub fn go() -> ::std::result::Result<String, Box<dyn Error>> { let mut s = String::new(); (&b"abc"[..]).read_to_string(&mut s)?; Ok(s) } }
pub fn run() {
    println!("{} {:?} {}", f::A, f::e(), f::e());
    println!("{:?} {:?} {} {:?} {} {:?} {}", s::w().upgrade(), r::w().upgrade(), o::go(), c::go(), t::go(), i::go(), i::ty(std::iter::empty().rev()));
    println!("{} {} {} {} {} {:?} {:?} {} {:?}", m::go(), n::go(), h::go(), b::go("b"), x::go(), x::e(), y::go(), z::go(), q::go());
}
