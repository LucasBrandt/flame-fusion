// C functions with `...`, with and without more than they have names for.
use std::ffi::{c_char, c_double, c_int, c_long, CStr};

extern "C" {
    fn open(path: *const c_char, flags: c_int, ...) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn read(fd: c_int, to: *mut u8, n: usize) -> isize;
    fn fcntl(fd: c_int, what: c_int, ...) -> c_int;
    fn snprintf(to: *mut c_char, n: usize, how: *const c_char, ...) -> c_int;
}

fn text(how: &CStr, n: c_int, x: c_double) -> String {
    let mut to = [0u8; 64];
    let len = unsafe { snprintf(to.as_mut_ptr().cast(), to.len(), how.as_ptr(), n, x) };
    format!("{} {}", len, CStr::from_bytes_until_nul(&to).unwrap().to_str().unwrap())
}

fn main() {
    unsafe {
        let fd = open(c"/dev/zero".as_ptr(), 0);
        let mut b = [1u8; 4];
        println!("{} {} {:?}", fd > 2, read(fd, b.as_mut_ptr(), 3), b);
        println!("{} {}", fcntl(fd, 1), fcntl(fd, 2, 1));
        println!("{}", fcntl(fd, 1));
        println!("{} {}", close(fd), fcntl(fd, 1));
        println!("{}", open(b"/nowhere/at/all\0".as_ptr() as *const _, 0));

        let mut to = [0u8; 32];
        let n = snprintf(to.as_mut_ptr().cast(), 32, c"%s-%c-%ld%%".as_ptr(), c"one".as_ptr(), b'x' as c_int, (1i64 << 40) as c_long);
        println!("{} {:?}", n, CStr::from_bytes_until_nul(&to));
        println!("{} {}", snprintf(to.as_mut_ptr().cast(), 3, c"plain".as_ptr()), to[1] as char);
    }
    println!("{}", text(c"%d %.3f", -5, 2.0 / 3.0));
    println!("{}", text(c"%05d|%8.2e", 42, 12345.678));
}
