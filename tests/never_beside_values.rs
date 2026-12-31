#![allow(dead_code, unused, unreachable_code)]
use std::mem::size_of;
#[derive(Clone, Copy)]
enum E { A(!), B(u8) }
#[derive(Clone, Copy)]
enum Only { A(!, u8) }
#[repr(C)]
union U { u: u8, e: E, n: (u8, !) }
fn never(x: &!) -> ! { *x }
fn read(u: &U) -> Option<u8> { unsafe { match u.e { E::A(x) => x, E::B(n) => Some(n) } } }
fn cast(p: *const u8) -> *const ! { p.cast() }
fn go(x: Result<u8, !>) -> u8 { let Ok(n) = x; n }
fn turned() { let x: ! = unsafe { std::mem::transmute::<(), !>(()) }; never(&x) }
fn main() {
    let u = U { e: E::B(7) };
    println!("{:?} {} {}", read(&u), size_of::<E>(), size_of::<Only>());
    let n = 5u8;
    let p = cast(&n);
    println!("{}", unsafe { *p.cast::<u8>() });
    println!("{}", go(Ok(3)));
    let v: Vec<!> = Vec::new();
    println!("{:?} {:?}", v, None::<!>);
    if n > 6 { turned() }
}
