// exit: 101
struct B(u8); impl Drop for B { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() { let h = std::thread::spawn(|| std::panic::panic_any(B(1))); let r = h.join(); println!("joined"); drop(r); let h = std::thread::spawn(|| std::panic::panic_any(B(2))); std::thread::sleep(std::time::Duration::from_millis(100)); println!("before"); drop(h); let r = std::panic::catch_unwind(|| std::panic::panic_any(B(3))); println!("{}", r.is_err()); drop(r); let _k = B(4); std::panic::panic_any(B(5)); }
