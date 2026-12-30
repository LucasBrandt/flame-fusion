use std::io;
extern "C" { fn close(fd: i32) -> i32; fn getpid() -> i32; #[cfg_attr(target_os = "linux", link_name = "__errno_location")] fn __error() -> *mut i32; fn open(p: *const u8, flags: i32, ...) -> i32; }
fn main() {
    unsafe {
        println!("{}", close(-1));
        println!("{:?}", io::Error::last_os_error().raw_os_error());
        getpid();
        println!("{:?}", io::Error::last_os_error().raw_os_error());
        println!("{}", *__error());
        *__error() = 0;
        println!("{:?}", io::Error::last_os_error().raw_os_error());
        println!("{}", open(b"/nowhere/x\0".as_ptr(), 0));
        println!("{} {}", *__error(), io::Error::last_os_error());
        *__error() = 5;
        println!("{}", io::Error::last_os_error());
        println!("{:?}", std::fs::read("/nowhere").is_err());
        println!("{}", *__error());
        std::thread::spawn(|| { close(-1); println!("{}", *__error()); }).join().unwrap();
        *__error() = 7;
        std::thread::spawn(|| { println!("{}", *__error()); close(-1); }).join().unwrap();
        println!("{}", *__error());
    }
}
