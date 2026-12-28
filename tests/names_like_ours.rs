use std::cell::RefCell; use std::sync::Mutex;
struct Guard(&'static str); struct Iter { n: u8 } struct Lazy(u8); struct Atomic(u8); struct Slice<'a>(&'a [u8]);
impl Iterator for Iter { type Item = u8; fn next(&mut self) -> Option<u8> { self.n += 1; (self.n < 4).then_some(self.n) } }
fn main() { let r = RefCell::new((1, 2)); println!("{} {}", r.borrow().0, Guard("x").0); let m = Mutex::new((3, "k")); { let mut g = m.lock().unwrap(); g.0 = 4; println!("{} {}", g.0, g.1); } println!("{:?}", Iter { n: 0 }.map(|x| x * 2).collect::<Vec<_>>()); println!("{:?}", [1, 2].iter().zip(Iter { n: 1 }).collect::<Vec<_>>()); println!("{} {} {:?}", Lazy(3).0, Atomic(4).0, Slice(&[1]).0); }
