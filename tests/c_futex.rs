use std::ffi::{c_int, c_void};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::SeqCst};
use std::time::Duration;
#[cfg(target_os = "macos")]
unsafe extern "C" {
    fn os_sync_wait_on_address(p: *mut c_void, x: u64, n: usize, flags: u32) -> c_int;
    fn os_sync_wait_on_address_with_timeout(p: *mut c_void, x: u64, n: usize, flags: u32, clock: u32, ns: u64) -> c_int;
    fn os_sync_wake_by_address_any(p: *mut c_void, n: usize, flags: u32) -> c_int;
    fn os_sync_wake_by_address_all(p: *mut c_void, n: usize, flags: u32) -> c_int;
}
#[cfg(target_os = "macos")]
fn main() {
    #[repr(C, align(8))] struct Gate { state: AtomicU32, pad: u32, wide: AtomicU64 }
    let g = Gate { pad: 7, state: AtomicU32::new(u32::MAX), wide: AtomicU64::new(7) };
    let (s, w) = (g.state.as_ptr().cast::<c_void>(), g.wide.as_ptr().cast::<c_void>());
    let why = || std::io::Error::last_os_error().raw_os_error();
    unsafe {
        println!("{} {}", os_sync_wait_on_address(s, 3, 4, 0), g.pad);
        println!("{} {:?}", os_sync_wait_on_address_with_timeout(s, u32::MAX as u64, 4, 0, 32, 5_000_000), why());
        println!("{} {:?}", os_sync_wait_on_address_with_timeout(w, 7, 8, 0, 32, 5_000_000), why());
        println!("{} {:?}", os_sync_wait_on_address(w, 7, 3, 0), why());
        println!("{} {:?}", os_sync_wait_on_address_with_timeout(w, 7, 8, 0, 32, 0), why());
        println!("{} {:?}", os_sync_wake_by_address_any(s, 4, 0), why());
        println!("{} {:?}", os_sync_wake_by_address_all(s, 4, 0), why());
        println!("{} {:?}", os_sync_wake_by_address_all(s, 3, 0), why());
        println!("{} {:?}", os_sync_wake_by_address_all(s, 4, 2), why());
        println!("{} {:?}", os_sync_wait_on_address(w, 5, 8, 2), why());
    }
    std::thread::scope(|t| {
        for _ in 0..3 {
            t.spawn(|| while g.state.load(SeqCst) == u32::MAX { unsafe { os_sync_wait_on_address(g.state.as_ptr().cast(), u32::MAX as u64, 4, 0); } });
        }
        std::thread::sleep(Duration::from_millis(100));
        unsafe {
            println!("{} {:?}", os_sync_wake_by_address_all(g.state.as_ptr().cast(), 4, 1), why());
            println!("{} {:?}", os_sync_wait_on_address_with_timeout(g.state.as_ptr().cast(), u32::MAX as u64, 4, 1, 32, 5_000_000), why());
            println!("{} {:?}", os_sync_wait_on_address_with_timeout(g.state.as_ptr().cast(), u64::from(u32::MAX) | 7 << 32, 8, 0, 32, 5_000_000), why());
            println!("{} {:?}", os_sync_wake_by_address_all(g.state.as_ptr().cast(), 8, 0), std::io::Error::last_os_error().raw_os_error());
            println!("{}", os_sync_wake_by_address_any(g.state.as_ptr().cast(), 4, 0));
            g.state.store(0, SeqCst);
            println!("{}", os_sync_wake_by_address_all(g.state.as_ptr().cast(), 4, 0));
        }
    });
    println!("open");
}
#[cfg(not(target_os = "macos"))]
fn main() {}
