use std::ffi::{c_int, c_short, c_ulong, c_void, c_char, CStr};
#[repr(C)] #[derive(Debug, Clone, Copy)]
struct Pollfd { fd: c_int, events: c_short, revents: c_short }
#[repr(C)] struct IoVec { base: *mut c_void, len: usize }
#[repr(C)] struct Tm { a: [c_int; 9], gmtoff: i64, zone: *mut c_char }
extern "C" {
    fn poll(p: *mut Pollfd, n: u32, t: c_int) -> c_int;
    fn pipe(fds: &mut [c_int; 2]) -> c_int;
    fn close(fd: c_int) -> c_int;
    fn write(fd: c_int, p: *const c_void, n: usize) -> isize;
    fn writev(fd: c_int, v: *const IoVec, n: c_int) -> isize;
    fn readv(fd: c_int, v: *const IoVec, n: c_int) -> isize;
    fn ioctl(fd: c_int, req: c_ulong, ...) -> c_int;
    fn gmtime_r(t: *const i64, tm: *mut Tm) -> *mut Tm;
    fn snprintf(to: &mut [c_char; 20], n: usize, f: *const c_char, ...) -> c_int;
}
fn main() {
    unsafe {
        let mut fds = [0; 2];
        println!("{} {}", pipe(&mut fds), fds[0] > 2 && fds[1] > fds[0]);
        let mut p = [Pollfd { fd: fds[0], events: 1, revents: 0 }, Pollfd { fd: fds[1], events: 4, revents: 0 }];
        println!("{} {} {}", poll(p.as_mut_ptr(), 2, 0), p[0].revents, p[1].revents);
        println!("{}", write(fds[1], b"hello".as_ptr().cast(), 5));
        println!("{} {} {}", poll(p.as_mut_ptr(), 2, 0), p[0].revents, p[1].revents);
        let mut n = 0;
        ioctl(fds[0], if cfg!(target_os = "linux") { 0x541B } else { 0x4004667f }, &mut n); // FIONREAD
        println!("{n}");
        let mut a = *b"abc";
        let mut b = vec![100u8, 101];
        let v = [IoVec { base: a.as_mut_ptr().cast(), len: 3 }, IoVec { base: b.as_mut_ptr().cast(), len: 2 }];
        println!("{}", writev(fds[1], v.as_ptr(), 2));
        let mut c = [0u8; 4];
        let mut d = [0u8; 16];
        let v = [IoVec { base: c.as_mut_ptr().cast(), len: 4 }, IoVec { base: d.as_mut_ptr().cast(), len: 16 }];
        println!("{}", readv(fds[0], v.as_ptr(), 2));
        println!("{:?} {:?}", c, &d[..6]);
        println!("{} {}", close(fds[0]), close(fds[1]));
        let mut tm = std::mem::MaybeUninit::<Tm>::zeroed();
        let r = gmtime_r(&86400, tm.as_mut_ptr());
        println!("{}", r == tm.as_mut_ptr());
        let tm = tm.assume_init();
        println!("{:?} {} {:?}", tm.a, tm.gmtoff, CStr::from_ptr(tm.zone));
        let mut to = [0 as c_char; 20];
        let len = snprintf(&mut to, 20, c"%d-%s".as_ptr(), 42, c"end".as_ptr());
        println!("{} {:?}", len, CStr::from_ptr(to.as_ptr()));
    }
}
