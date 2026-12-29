use std::panic::{catch_unwind, AssertUnwindSafe};
use std::cell::RefCell;
struct Log<'a>(&'a AssertUnwindSafe<RefCell<Vec<u32>>>, u32);
impl Drop for Log<'_> { fn drop(&mut self) { self.0.0.borrow_mut().push(self.1); } }
fn main() {
    let log = AssertUnwindSafe(RefCell::new(vec![]));
    let _ = catch_unwind(|| { let _a = Log(&log, 1); let _b = Log(&log, 2); });
    println!("{:?} {:?}", log.0.borrow(), log.borrow().len());
    let mut n = AssertUnwindSafe(5); n.0 += 1; *n += 1; println!("{}", n.0);
    let r = catch_unwind(AssertUnwindSafe(|| { n.0 += 1; n.0 })); println!("{:?}", r.unwrap());
    let s = AssertUnwindSafe(String::from("x")); let t = s.0; println!("{t}");
}
