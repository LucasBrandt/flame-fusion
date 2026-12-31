use std::cell::{Cell, RefCell}; use std::panic::{catch_unwind, AssertUnwindSafe};
#[derive(Clone)] struct S<'a>(RefCell<&'a Vec<i32>>);
fn main() { let k = vec![1]; let c = RefCell::new(&k); { let _g = c.borrow_mut(); println!("{}", catch_unwind(AssertUnwindSafe(|| { let _ = c.clone(); })).is_err()); }
 let s = S(RefCell::new(&k)); { let _g = s.0.borrow_mut(); println!("{}", catch_unwind(AssertUnwindSafe(|| { let _ = s.clone(); })).is_err()); } println!("{:?}", s.clone().0);
 let v = vec![(1, RefCell::new(&k))]; { let _g = v[0].1.borrow_mut(); println!("{}", catch_unwind(AssertUnwindSafe(|| { let _ = v.clone(); })).is_err()); } 
 let a = AssertUnwindSafe(Cell::new(1)); let b = &a; let c = b.clone(); c.set(2); println!("{}", a.get()); let d = a.clone(); d.set(3); println!("{}", a.get()); }
