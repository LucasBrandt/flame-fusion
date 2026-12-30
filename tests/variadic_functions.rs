// Functions that take any number of arguments, C's variables, and functions by their address.

mod part_v1 {
use std::ffi::{c_int, VaList};
unsafe extern "C" fn sum(n: u32, mut ap: ...) -> i64 { let mut s = 0; for _ in 0..n { s += unsafe { ap.next_arg::<i32>() } as i64; } s }
unsafe extern "C" fn my(count: u32, ap: ...) -> i32 { unsafe { vmy(count, ap) } }
unsafe fn vmy(count: u32, mut ap: VaList<'_>) -> i32 { let mut s = 0; for _ in 0..count { s += unsafe { ap.next_arg::<i32>() }; } s }
unsafe extern "C" fn print(fmt: *const u8, mut args: ...) { let mut p = fmt; unsafe { while *p != 0 { match *p { b'd' => print!("{} ", args.next_arg::<c_int>()), b'f' => print!("{} ", args.next_arg::<f64>()), b's' => { let s = args.next_arg::<*const u8>(); let mut q = s; while *q != 0 { print!("{}", *q as char); q = q.add(1); } print!(" "); } b'u' => print!("{} ", args.next_arg::<u32>()), b'l' => print!("{} ", args.next_arg::<u64>()), _ => {} } p = p.add(1); } println!(); } }
unsafe extern "C" fn nothing(_: ...) -> u8 { 7 }
unsafe extern "C" fn unnamed(a: i32, mut rest: ...) -> i32 { let b = rest.clone(); let x: i32 = unsafe { rest.next_arg() }; drop(rest); let mut b = b; a + x + unsafe { b.next_arg::<i32>() } }
pub fn main() { unsafe {
    println!("{} {}", sum(3, 1, 2, -7), sum(0)); println!("{}", my(3, 42i32, -7i32, 20i32));
    print(c"dfsul".as_ptr().cast(), -1, 2.5f64, c"text".as_ptr(), -1i32, -2i64); println!("{} {}", nothing(), nothing(1, 2.0, 3)); println!("{}", unnamed(1, 2, 3));
    let f: unsafe extern "C" fn(u32, ...) -> i64 = sum; println!("{}", f(2, 5, 6)); let fs = [f, sum]; println!("{}", fs[1](1, 9));
} }
}

mod part_v2 {
use std::hash::*; use std::collections::hash_map::DefaultHasher;
fn a(x: i32) -> i32 { x } fn b(x: i32) -> i32 { x + 1 }
fn h<T: Hash>(t: T) -> u64 { let mut s = DefaultHasher::new(); t.hash(&mut s); s.finish() }
pub fn main() { let p: fn(i32) -> i32 = a; let q: fn(i32) -> i32 = b; println!("{} {} {}", p < q || q < p, p <= p, p < p); println!("{} {}", h(p) == h(p.clone()), h(p) == h(q)); println!("{}", p == q); }
}

mod part_z {
use std::ffi::{c_char, c_int, CStr};
mod foo { extern "C" { pub static no_such_thing: u32; } }
extern "C" { static environ: *const *const c_char; static mut opterr: c_int; #[link_name = "optind"] static mut index: c_int; }
pub fn main() { unsafe {
    let mut n = 0; let mut found = false; while !(*environ.add(n)).is_null() { found = found || CStr::from_ptr(*environ.add(n)).to_str().unwrap().starts_with("PATH="); n += 1; } println!("{} {found}", n > 0);
    println!("{} {}", opterr, index); opterr = 0; println!("{}", opterr); let p = &raw mut opterr; *p += 5; println!("{} {}", opterr, *p);
} }
}

fn main() {
    part_v1::main();
    part_v2::main();
    part_z::main();
}
