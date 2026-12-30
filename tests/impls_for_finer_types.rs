use std::error::Error;
use std::pin::Pin;
use std::sync::atomic;
trait Tr { fn who(&self) -> &'static str; const N: u8; type A; }
impl Tr for *const u8 { fn who(&self) -> &'static str { "const" } const N: u8 = 1; type A = u8; }
impl Tr for *mut u8 { fn who(&self) -> &'static str { "mut" } const N: u8 = 2; type A = u16; }
impl Tr for dyn Error { fn who(&self) -> &'static str { "error" } const N: u8 = 3; type A = u32; }
impl Tr for dyn Error + Send { fn who(&self) -> &'static str { "error+send" } const N: u8 = 4; type A = u64; }
impl Tr for dyn Error + Send + Sync { fn who(&self) -> &'static str { "error+send+sync" } const N: u8 = 5; type A = u128; }
impl Tr for &mut u8 { fn who(&self) -> &'static str { "&mut" } const N: u8 = 6; type A = [u8; 3]; }
impl Tr for Pin<&mut u8> { fn who(&self) -> &'static str { "pin" } const N: u8 = 7; type A = [u8; 5]; }
impl Tr for fn() { fn who(&self) -> &'static str { "fn" } const N: u8 = 8; type A = [u8; 6]; }
impl Tr for unsafe fn() { fn who(&self) -> &'static str { "unsafe fn" } const N: u8 = 9; type A = [u8; 7]; }
impl Tr for extern "C" fn() { fn who(&self) -> &'static str { "extern fn" } const N: u8 = 10; type A = [u8; 9]; }
impl Tr for std::cmp::Ordering { fn who(&self) -> &'static str { "cmp" } const N: u8 = 11; type A = [u8; 10]; }
impl Tr for atomic::Ordering { fn who(&self) -> &'static str { "atomic" } const N: u8 = 12; type A = [u8; 11]; }
impl Tr for Box<dyn Error> { fn who(&self) -> &'static str { "box error" } const N: u8 = 13; type A = [u8; 12]; }
impl Tr for Box<dyn Error + Send> { fn who(&self) -> &'static str { "box error+send" } const N: u8 = 14; type A = [u8; 13]; }
impl Tr for fn(&u8) { fn who(&self) -> &'static str { "for<'a> fn(&'a u8)" } const N: u8 = 15; type A = [u8; 14]; }
impl Tr for fn(&'static u8) { fn who(&self) -> &'static str { "fn(&'static u8)" } const N: u8 = 16; type A = [u8; 15]; }
fn show<T: Tr + ?Sized>(t: &T) where T::A: Sized { println!("{} {} {}", t.who(), T::N, std::mem::size_of::<T::A>()); }
struct Holder<T: Tr>(T);
impl<T: Tr> Holder<T> { fn say(&self) { show(&self.0); println!("  held {}", self.0.who()); } }
fn plain() {}
unsafe fn risky() {}
extern "C" fn c() {}
fn takes(_: &u8) {}
#[derive(Debug)] struct E1;
impl std::fmt::Display for E1 { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("e1") } }
impl Error for E1 {}
fn main() {
    let mut x = 5u8;
    let p: *const u8 = &x; let q: *mut u8 = &mut x;
    show(&p); show(&q); println!("{} {}", p.who(), q.who());
    show(&q.cast_const()); show(&(p as *mut u8)); show(&(&raw const x)); show(&(&raw mut x));
    show(&p.wrapping_add(1)); show(&q.wrapping_add(1)); show(&std::ptr::null::<u8>()); show(&std::ptr::null_mut::<u8>()); show(&q.cast::<u8>());
    let e: Box<dyn Error> = Box::new(E1); show(&*e); show(&e); println!("{} {}", e.who(), (*e).who());
    let e: Box<dyn Error + Send> = Box::new(E1); show(&*e); show(&e); println!("{} {}", e.who(), (*e).who());
    let e: Box<dyn Error + Send + Sync> = Box::new(E1); show(&*e); println!("{}", (*e).who());
    let e: &(dyn Error + Sync + Send) = &E1; show(e); println!("{} {}", e.who(), e);
    let mut y = 6u8; let mut z = 7u8;
    { let r = &mut y; show(&r); println!("{}", r.who()); }
    let r = Pin::new(&mut z); show(&r); println!("{} {}", r.who(), *r);
    show(&(plain as fn())); show(&(risky as unsafe fn())); show(&(c as extern "C" fn())); show(&(plain as unsafe fn()));
    println!("{} {} {}", (plain as fn()).who(), (risky as unsafe fn()).who(), (c as extern "C" fn()).who());
    show(&1.cmp(&2)); show(&atomic::Ordering::SeqCst); println!("{} {}", std::cmp::Ordering::Less.who(), atomic::Ordering::Relaxed.who());
    let o = atomic::Ordering::Release; show(&o);
    show::<fn(&u8)>(&(takes as fn(&u8))); show::<fn(&'static u8)>(&(takes as fn(&'static u8)));
    let f: fn(&u8) = takes; let g: fn(&'static u8) = takes; println!("{} {}", f.who(), g.who());
    Holder(p).say(); Holder(q).say(); Holder(plain as fn()).say(); Holder(risky as unsafe fn()).say(); Holder(Box::new(E1) as Box<dyn Error + Send>).say(); Holder(Box::new(E1) as Box<dyn Error>).say();
    println!("{} {}", <*const u8 as Tr>::N, <*mut u8>::N);
    println!("{} {}", std::mem::size_of::<<Pin<&mut u8> as Tr>::A>(), std::mem::size_of::<<&mut u8 as Tr>::A>());
    println!("{} {}", std::mem::size_of::<<dyn Error as Tr>::A>(), std::mem::size_of::<<dyn Error + Send as Tr>::A>());
    let all: Vec<Box<dyn Fn() -> &'static str>> = vec![Box::new(move || p.who()), Box::new(move || q.who())];
    for f in &all { println!("{}", f()); }
}
