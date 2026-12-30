#![allow(unconditional_panic)]
use std::ops::{Index, IndexMut}; use std::collections::*; use std::cell::RefCell;
fn main() { std::panic::set_hook(Box::new(|i| println!("{}:{}:{}", i.location().unwrap().file(), i.location().unwrap().line(), i.location().unwrap().column())));
 fn t(f: impl FnOnce() + std::panic::UnwindSafe) { println!("{}", std::panic::catch_unwind(f).is_err()); }
 let nope: Option<()> = None; t(|| nope.unwrap()); t(|| nope.expect("")); let oops: Result<(), ()> = Err(()); t(|| oops.unwrap()); t(|| oops.expect("")); let fine: Result<(), ()> = Ok(()); t(|| fine.unwrap_err()); t(|| fine.expect_err(""));
 let mut small = [0]; t(move || { small.index(1); }); t(move || { small[1]; }); t(move || { small.index_mut(1); }); t(move || { small[1] += 1; });
 let sorted: BTreeMap<bool, bool> = Default::default(); t(|| { sorted.index(&false); }); t(|| { sorted[&false]; }); let unsorted: HashMap<bool, bool> = Default::default(); t(|| { unsorted.index(&false); }); t(|| { unsorted[&false]; });
 let w: VecDeque<()> = Default::default(); t(|| { w.index(1); }); t(|| { w[1]; }); let mut v = vec![1]; t(move || { v.index(3..); }); let mut v = vec![1]; t(move || { v.index_mut(..9)[0] = 1; }); let mut s = String::from("abc"); t(move || { s.index(5..); }); let mut s = String::from("é"); t(move || { s.index_mut(1..); }); "x".index(..); t(|| { "é".index(1..); });
 let r: RefCell<()> = Default::default(); let _c = r.borrow_mut(); t(std::panic::AssertUnwindSafe(|| { r.borrow(); })); t(std::panic::AssertUnwindSafe(|| { r.borrow_mut(); })); }
