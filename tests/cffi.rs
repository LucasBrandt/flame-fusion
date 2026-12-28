// Calling C with strings, buffers and callbacks.
use std::ffi::{c_char, c_int, c_void, CStr, CString};
extern "C" {
    fn strlen(s: *const c_char) -> usize;
    fn atoi(s: *const c_char) -> c_int;
    fn strchr(s: *const c_char, c: c_int) -> *const c_char;
    fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void;
    fn qsort(base: *mut c_void, n: usize, size: usize, cmp: extern "C" fn(*const c_void, *const c_void) -> c_int);
    fn malloc(n: usize) -> *mut c_void;
    fn free(p: *mut c_void);
    fn getenv(s: *const c_char) -> *const c_char;
    fn abs(x: c_int) -> c_int;
}
extern "C" fn descending(a: *const c_void, b: *const c_void) -> c_int {
    let (a, b) = unsafe { (*(a as *const i32), *(b as *const i32)) };
    b.cmp(&a) as c_int
}
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
struct Rec { id: u16, score: f32 }
extern "C" fn by_score(a: *const c_void, b: *const c_void) -> c_int {
    let (a, b) = unsafe { (&*(a as *const Rec), &*(b as *const Rec)) };
    a.score.partial_cmp(&b.score).unwrap() as c_int
}
fn length(s: &str) -> Result<usize, std::ffi::NulError> { let c = CString::new(s)?; Ok(unsafe { strlen(c.as_ptr()) }) }
fn main() {
    println!("{:?} {}", length("héllo"), length("a\0b").unwrap_err());
    unsafe {
        println!("{} {}", atoi(c"42abc".as_ptr()), abs(-3));
        let text = CString::new("key=value").unwrap();
        let eq = strchr(text.as_ptr(), '=' as c_int);
        println!("{:?} {}", CStr::from_ptr(eq.add(1)), eq.offset_from(text.as_ptr()));
        println!("{}", strchr(text.as_ptr(), 'z' as c_int).is_null());
        let mut v = [3, 1, 4, 1, 5, 9, 2, 6];
        qsort(v.as_mut_ptr() as *mut c_void, v.len(), 4, descending);
        println!("{:?}", v);
        let mut recs = vec![Rec { id: 1, score: 2.5 }, Rec { id: 2, score: -1.0 }, Rec { id: 3, score: 0.5 }];
        qsort(recs.as_mut_ptr().cast(), recs.len(), std::mem::size_of::<Rec>(), by_score);
        println!("{:?}", recs);
        let src = [1u16, 2, 3];
        let mut dst = [0u16; 3];
        memcpy(dst.as_mut_ptr().cast(), src.as_ptr().cast(), 4);
        println!("{:?}", dst);
        let p = malloc(8) as *mut u32;
        p.write(7);
        *p.add(1) = 8;
        println!("{:?}", std::slice::from_raw_parts(p, 2));
        free(p.cast());
        println!("{}", getenv(c"NO_SUCH_VARIABLE".as_ptr()).is_null());
    }
    let owned = CString::new(vec![b'h', b'i']).unwrap();
    let raw = owned.into_raw();
    unsafe { *raw = b'H' as c_char; println!("{:?}", CString::from_raw(raw).into_string()); }
    let c = c"tab\t\x80end";
    println!("{:?} {} {:?} {:?}", c, c.to_string_lossy(), c.to_str().is_err(), c.to_bytes().len());
    println!("{:?} {:?}", CStr::from_bytes_with_nul(b"no nul"), CStr::from_bytes_until_nul(b"ab\0cd\0").unwrap());
}
