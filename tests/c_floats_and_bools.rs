use std::ffi::{c_int, c_void};
#[repr(C)] struct Lock { opaque: u32 }
unsafe extern "C" {
    fn sqrtf(x: f32) -> f32;
    fn os_unfair_lock_trylock(l: *mut Lock) -> bool;
    fn os_unfair_lock_unlock(l: *mut Lock);
    fn abs(x: c_int) -> c_int;
    #[link_name = "abs"] fn labs8(x: i32) -> u8;
    #[link_name = "abs"] fn from_bool(x: bool) -> i32;
    fn toupper(c: c_int) -> c_int;
}
#[allow(clashing_extern_declarations)]
mod other { unsafe extern "C" { pub fn abs(x: i64) -> i64; } }
fn main() {
    unsafe {
        let x = sqrtf(2.0); println!("{x} {}", x * 1.1);
        let mut l = Lock { opaque: 0 };
        let a = os_unfair_lock_trylock(&mut l); let b = os_unfair_lock_trylock(&mut l);
        println!("{a} {b} {}", if a && !b { "held" } else { "?" });
        os_unfair_lock_unlock(&mut l);
        println!("{} {}", abs(-3), other::abs(-4) as i32);
        println!("{} {}", labs8(-7), from_bool(true));
        println!("{}", toupper('a' as i32) as u8 as char);
    }
}
