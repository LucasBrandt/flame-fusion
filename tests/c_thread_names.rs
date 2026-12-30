use std::ffi::{c_char, c_int, c_void, CStr};
unsafe extern "C" {
    fn pthread_self() -> *mut c_void;
    fn pthread_getname_np(t: *mut c_void, to: *mut c_char, n: usize) -> c_int;
    #[cfg(target_os = "macos")]
    fn pthread_setname_np(name: *const c_char) -> c_int;
}
#[cfg(target_os = "macos")]
fn set(name: &CStr) -> c_int { unsafe { pthread_setname_np(name.as_ptr()) } }
#[cfg(target_os = "macos")]
fn get(n: usize) -> (c_int, String) {
    let mut to = vec![b'?'; n];
    let r = unsafe { pthread_getname_np(pthread_self(), to.as_mut_ptr().cast(), n) };
    (r, to.iter().map(|b| *b as char).collect::<String>().replace('\0', "|"))
}
#[cfg(target_os = "macos")]
fn main() {
    println!("{:?}", get(5));
    std::thread::Builder::new().name("weaver".into()).spawn(|| {
        println!("{:?} {:?} {:?} {:?}", get(9), get(7), get(4), get(1));
        println!("{} {:?} {:?}", set(c"spinner"), get(9), std::thread::current().name());
        println!("{}", set(&std::ffi::CString::new(vec![b'x'; 64]).unwrap()));
        println!("{} {}", std::io::Error::last_os_error(), get(9).1);
        println!("{} {:?}", set(c""), get(3));
    }).unwrap().join().unwrap();
    std::thread::spawn(|| println!("{:?}", get(3))).join().unwrap();
}
#[cfg(not(target_os = "macos"))]
fn main() {}
