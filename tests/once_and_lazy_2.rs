use std::sync::*; use std::cell::*;
fn main() { let mut c = OnceLock::new(); println!("{:?}", c.get_mut()); c.set(92).unwrap(); *c.get_mut().unwrap() += 1; println!("{:?} {:?}", c.get(), c); if let Some(x) = c.get_mut() { *x = 7; } println!("{:?}", c.into_inner());
 let mut d = OnceCell::new(); println!("{:?}", d.get_mut()); d.set(92).unwrap(); *d.get_mut().unwrap() += 1; println!("{:?} {:?}", d.get(), d); let mut s = OnceLock::from(String::from("a")); s.get_mut().unwrap().push('b'); println!("{s:?}");
 let mut l = LazyLock::new(|| vec![1]); LazyLock::force_mut(&mut l).push(2); println!("{l:?}"); LazyLock::get_mut(&mut l).unwrap().clear(); println!("{l:?}"); let mut n = LazyLock::new(|| 5); *LazyLock::force_mut(&mut n) += 1; println!("{} {:?}", *n, n); *LazyLock::get_mut(&mut n).unwrap() = 9; println!("{}", *n); *n += 1; println!("{n:?}");
 let mut m = LazyCell::new(|| 5); *LazyCell::force_mut(&mut m) += 1; println!("{} {:?}", *m, m); }
