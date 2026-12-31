// exit: 134
use std::ffi::c_int;
unsafe extern "C" { fn atexit(f: extern "C" fn()) -> c_int; fn exit(code: c_int) -> !; }
extern "C" fn bye() { println!("bye"); panic!("at the end"); }
fn main() { unsafe { atexit(bye); if std::env::args().count() == 1 { exit(3) } } }
