use std::ffi::{c_int, c_void};
#[cfg(target_vendor = "apple")] type Key = u64;
#[cfg(not(target_vendor = "apple"))] type Key = u32;
extern "C" {
    fn pthread_key_create(k: *mut Key, drop: Option<extern "C" fn(*mut c_void)>) -> c_int;
    fn pthread_setspecific(k: Key, p: *const c_void) -> c_int;
}
extern "C" fn end(p: *mut c_void) {
    let t = std::thread::current();
    println!("{} {:?} {}", p.addr(), t.name(), t.id() == std::thread::current().id());
}
struct Bye; impl Drop for Bye { fn drop(&mut self) { println!("bye {:?}", std::thread::current().name()); } }
thread_local! { static BYE: Bye = Bye; }
fn main() {
    unsafe {
        let mut a = 0;
        pthread_key_create(&mut a, Some(end));
        let id = std::thread::Builder::new().name("t".to_string()).spawn(move || {
            pthread_setspecific(a, std::ptr::without_provenance(3));
            BYE.with(|_| println!("{:?}", std::thread::current().name()));
        }).unwrap().join();
        println!("{}", id.is_ok());
    }
}
