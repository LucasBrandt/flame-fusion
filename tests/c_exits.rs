// exit: 101
use std::ffi::{c_char, c_int};
unsafe extern "C" { fn printf(_: *const c_char, ...) -> c_int; fn puts(s: *const c_char) -> c_int; fn atexit(f: extern "C" fn()) -> c_int; }
extern "C" fn bye() { println!("bye"); }
extern "C" fn bye2() { println!("bye 2"); }
struct D; impl Drop for D { fn drop(&mut self) { println!("dropped"); } }
fn main() {
    let _d = D; let n = std::env::args().count();
    unsafe {
        printf(c"test\n".as_ptr()); printf(c"number = %d\n".as_ptr(), 3); printf(c"%d, %d".as_ptr(), 10, 5);
        println!("rust first"); puts(c"c".as_ptr());
        atexit(bye); atexit(bye2);
    }
    if n == 1 { panic!("out") }
}
