use std::ffi::{c_char, c_int, c_long, CStr};
extern "C" { fn strtol(s: *const c_char, end: *mut *mut c_char, base: c_int) -> c_long; fn strsep(s: *mut *mut c_char, d: *const c_char) -> *mut c_char; fn qsort(b: *mut u8, n: usize, s: usize, f: extern "C" fn(*const u8, *const u8) -> c_int);
 fn asprintf(to: *mut *mut c_char, f: *const c_char, ...) -> c_int; fn free(p: *mut c_char); }
extern "C" fn by_str(a: *const u8, b: *const u8) -> c_int { unsafe { let (a, b) = (*(a as *const *const c_char), *(b as *const *const c_char)); CStr::from_ptr(a).cmp(CStr::from_ptr(b)) as c_int } }
fn main() {
    unsafe {
        let s = c"123abc";
        let mut end = std::ptr::null_mut();
        println!("{}", strtol(s.as_ptr(), &mut end, 10));
        println!("{:?} {}", CStr::from_ptr(end), end.offset_from(s.as_ptr()));
        let mut text = *b"a,bc,d\0";
        let mut at = text.as_mut_ptr() as *mut c_char;
        while !at.is_null() { print!("{:?} ", CStr::from_ptr(strsep(&mut at, c",".as_ptr()))); }
        println!("{:?}", text);
        let mut names = [c"pear".as_ptr(), c"fig".as_ptr(), c"apple".as_ptr()];
        qsort(names.as_mut_ptr().cast(), 3, 8, by_str);
        println!("{:?}", names.map(|n| CStr::from_ptr(n)));
        let mut out = std::ptr::null_mut();
        println!("{}", asprintf(&mut out, c"%s-%d".as_ptr(), c"x".as_ptr(), 7));
        println!("{:?}", CStr::from_ptr(out));
        free(out);
    }
}
