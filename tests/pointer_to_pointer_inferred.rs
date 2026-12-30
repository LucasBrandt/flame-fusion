use std::ptr;
fn set(s: *const i32, end: *mut *mut i32) { unsafe { *end = s.add(2) as *mut i32; } }
fn main() {
    let a = [1, 2, 3, 4];
    let mut end = ptr::null_mut();
    set(a.as_ptr(), &mut end);
    unsafe { println!("{} {}", end.offset_from(a.as_ptr()), *end.add(1)); }
    let mut e2 = ptr::null_mut();
    set(a.as_ptr(), &raw mut e2);
    unsafe { println!("{} {}", e2.offset_from(a.as_ptr()), *e2.add(1)); }
}
