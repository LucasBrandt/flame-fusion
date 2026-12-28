use std::sync::*;
fn main() { let l = RwLock::new(1); println!("{:?}", l.try_read().map(|g| *g).is_ok()); if let Ok(mut g) = l.try_write() { *g += 1; } println!("{:?}", l.try_write().is_ok()); let g = l.try_read(); println!("{:?}", l.try_write().is_err()); drop(g); println!("{:?}", l.try_write().is_ok()); println!("{}", l.into_inner().unwrap()); }
