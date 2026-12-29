use std::sync::*; use std::cell::*;
fn main() {
  println!("{:?} {:?}", Mutex::new(5).get_mut(), Mutex::new(()).get_mut()); println!("{:?} {:?}", RwLock::new(5).get_mut(), RefCell::new(5).get_mut()); println!("{:?} {:?} {:?}", RwLock::new(()).get_mut(), RefCell::new(()).get_mut(), Cell::new(()).get_mut()); println!("{:?}", RefCell::new(()).borrow_mut()); println!("{:?}", OnceCell::from(()).get_mut());
  static P: LazyLock<i32> = LazyLock::new(|| panic!("bad")); for _ in 0..2 { println!("{:?}", std::panic::catch_unwind(|| *P).unwrap_err().downcast_ref::<&str>()); }
}
