use std::cell::Cell;
fn id() -> usize { thread_local! { static DUMMY: u8 = const { 0 } } DUMMY.with(|x| (x as *const u8).addr()) }
fn id2() -> usize { thread_local!(static D: u64 = 7); D.with(|x| x as *const u64 as usize) }
fn id3() -> usize { thread_local!(static D: Cell<u32> = const { Cell::new(1) }); D.with(|x| x as *const _ as usize) }
fn id4() -> usize { thread_local!(static D: (u8, char) = (1, 'a')); D.with(|x| { assert_eq!(x.0, 1); &x.1 as *const char as usize }) }
thread_local!(static N: u32 = 5);
fn main() {
  for f in [id, id2, id3, id4] { let a = f(); let b = std::thread::spawn(move || (f(), f())).join().unwrap(); println!("{} {} {}", a == f(), b.0 == b.1, a != 0); }
  let a = id2(); std::thread::scope(|s| { s.spawn(|| println!("{}", id2() != a)); });
  N.with(|n| { let p = n as *const u32; println!("{} {}", unsafe { *p }, *n + 1); });
  println!("{}", N.try_with(|n| std::ptr::eq(n, N.with(|m| m as *const u32))).unwrap());
}
