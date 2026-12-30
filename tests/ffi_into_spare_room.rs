use std::ffi::*;
extern "C" { fn confstr(name: c_int, buf: *mut c_char, len: usize) -> usize; fn pthread_self() -> *mut c_void; fn pthread_getname_np(t: *mut c_void, name: *mut c_char, len: usize) -> c_int; fn snprintf(b: *mut c_char, n: usize, f: *const c_char, ...) -> c_int; fn memset(p: *mut c_void, c: c_int, n: usize) -> *mut c_void; }
fn name() -> String { let mut b = vec![0u8; 100]; unsafe { pthread_getname_np(pthread_self(), b.as_mut_ptr().cast(), b.len()); } CStr::from_bytes_until_nul(&b).unwrap().to_str().unwrap().to_string() }
fn main() {
  let mut v: Vec<u8> = Vec::new(); let n = unsafe { confstr(1, std::ptr::null_mut(), 0) }; v.reserve(n);
  let m = unsafe { confstr(1, v.as_mut_ptr().cast(), v.capacity()) }; println!("{}", n == m); unsafe { v.set_len(m) }; println!("{:?} {:?}", v.pop(), String::from_utf8(v));
  let mut w: Vec<u8> = Vec::with_capacity(8); w.push(7); unsafe { memset(w.as_mut_ptr().add(1).cast(), 9, 3); w.set_len(4); } println!("{w:?}");
  let mut u: Vec<u32> = Vec::with_capacity(4); unsafe { memset(u.as_mut_ptr().cast(), 1, 8); u.set_len(2); } println!("{u:?}");
  let mut sp: Vec<u8> = Vec::with_capacity(16); unsafe { memset(sp.spare_capacity_mut().as_mut_ptr().cast(), 65, 3); sp.set_len(3); } println!("{:?}", std::str::from_utf8(&sp));
  let mut bx: Box<[std::mem::MaybeUninit<u8>]> = Box::new_uninit_slice(4); unsafe { memset(bx.as_mut_ptr().cast(), 3, 4); println!("{:?}", bx.assume_init()); }
  println!("{:?}", name());
  let long = "test_named".repeat(12);
  std::thread::Builder::new().name(long.clone()).spawn(move || { println!("{:?} {}", name(), long.starts_with(&name())); println!("{:?}", std::thread::current().name().map(|n| n.len())); }).unwrap().join().unwrap();
  std::thread::spawn(|| println!("{:?}", name())).join().unwrap();
  std::thread::Builder::new().name("ünï".into()).spawn(|| println!("{:?}", name())).unwrap().join().unwrap();
}
