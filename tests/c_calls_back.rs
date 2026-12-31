use std::ffi::{c_char, c_int, c_void};
unsafe extern "C" {
    fn printf(_: *const c_char, ...) -> c_int;
    fn atexit(f: extern "C" fn()) -> c_int;
    fn qsort(base: *mut c_void, n: usize, size: usize, by: Option<unsafe extern "C" fn(*const c_void, *const c_void) -> c_int>);
    fn bsearch(key: *const c_void, base: *const c_void, n: usize, size: usize, by: extern "C" fn(*const c_void, *const c_void) -> c_int) -> *mut c_void;
    fn close(fd: c_int) -> c_int;
}
extern "C" fn bye() { println!("bye {}", std::io::Error::last_os_error().raw_os_error().is_some()); }
unsafe extern "C" fn down(a: *const c_void, b: *const c_void) -> c_int { unsafe { (*(b as *const i32)).cmp(&*(a as *const i32)) as c_int } }
extern "C" fn up(a: *const c_void, b: *const c_void) -> c_int { unsafe { (*(a as *const i32)).cmp(&*(b as *const i32)) as c_int } }
fn main() {
    unsafe {
        println!("{} {:?}", close(-1), std::io::Error::last_os_error().kind());
        println!("{} {:?}", close(-1), std::io::Error::last_os_error().raw_os_error());
        let mut a = [3, -1, 7, 7, i32::MIN, 0];
        qsort(a.as_mut_ptr().cast(), a.len(), 4, Some(down));
        println!("{a:?}");
        a.reverse();
        let p = bsearch((&raw const a[4]).cast(), a.as_ptr().cast(), a.len(), 4, up) as *const i32;
        println!("{} {}", *p, bsearch((&raw const *&9).cast(), a.as_ptr().cast(), a.len(), 4, up).is_null());
        println!("{}", atexit(bye));
        printf(c"%d of C\n".as_ptr(), 1);
    }
    if std::env::args().count() == 1 { println!("end"); }
}
