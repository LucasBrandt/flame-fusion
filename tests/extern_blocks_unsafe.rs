use std::ffi::{c_char, c_int, c_void, CStr, VaList};
unsafe extern "C" {
    pub safe fn abs(x: c_int) -> c_int;
    pub unsafe fn strlen(p: *const c_char) -> usize;
    fn atoi(p: *const c_char) -> c_int;
    pub unsafe fn free(p: *mut c_void);
    unsafe fn snprintf(buf: *mut c_char, n: usize, f: *const c_char, args: ...) -> c_int;
    unsafe fn unused(...);
    unsafe fn unused2(ap: ...);
    pub safe static no_such_thing: [u8; 256];
    unsafe static mut nor_this: i32;
    unsafe fn vsnprintf(buf: *mut c_char, n: usize, fmt: *const c_char, ap: VaList<'_>) -> c_int;
}
unsafe extern "C" fn f3(ap: ...) {}
trait Tr { unsafe extern "C" fn f4(ap: ...); }
struct A;
impl Tr for A { unsafe extern "C" fn f4(mut ap: ...) { println!("{}", unsafe { ap.next_arg::<i32>() }); } }
unsafe extern "C" fn print(fmt: *const c_char, ap: ...) -> c_int {
    let mut buf = [0 as c_char; 64];
    let n = unsafe { vsnprintf(buf.as_mut_ptr(), 64, fmt, ap) };
    println!("[{}]", unsafe { CStr::from_ptr(buf.as_ptr()) }.to_str().unwrap());
    n
}
fn name<T>(_: T) -> &'static str { std::any::type_name::<T>() }
fn main() {
    println!("{} {} {}", abs(-4), unsafe { strlen(c"four".as_ptr()) }, unsafe { atoi(c"17".as_ptr()) });
    let f: extern "C" fn(c_int) -> c_int = abs;
    println!("{}", f(-9));
    println!("{}", name(abs as extern "C" fn(c_int) -> c_int));
    println!("{}", name(atoi as unsafe extern "C" fn(*const c_char) -> c_int));
    println!("{}", name(strlen as unsafe extern "C" fn(*const c_char) -> usize));
    unsafe {
        f3(1, 2, 3);
        A::f4(8);
        let mut b = [0 as c_char; 40];
        println!("{}", snprintf(b.as_mut_ptr(), 40, c"%d-%s-%.2f".as_ptr(), 5, c"x".as_ptr(), 1.5));
        println!("{:?}", CStr::from_ptr(b.as_ptr()));
        println!("{}", print(c"%d and %s".as_ptr(), 5, c"y".as_ptr()));
    }
}
