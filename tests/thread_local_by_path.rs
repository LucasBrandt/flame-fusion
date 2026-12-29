use std::cell::{Cell, RefCell}; fn next() -> u32 { std::thread_local! { static N: Cell<u32> = Cell::new(5); /// doc
 static M: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) }; } N.with(|n| { n.set(n.get() + 1); M.with_borrow_mut(|m| m.push(n.get())); n.get() + M.with(|m| m.borrow().len() as u32) }) }
fn other() -> u32 { thread_local!(static N: Cell<u32> = Cell::new(100)); N.set(N.get() + 1); N.get() } mod k { std::thread_local! { pub static Z: std::cell::Cell<i32> = std::cell::Cell::new(1); } }
fn main() { println!("{} {} {}", next(), next(), other()); println!("{:?}", std::thread::spawn(|| (next(), other())).join()); k::Z.with(|z| z.set(3)); println!("{} {}", k::Z.get(), other()); }
