// LazyCell and LazyLock in one program: each stays what it is.
use std::cell::LazyCell;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{LazyLock, Mutex};

#[derive(Debug, PartialEq)]
struct Loud(u8);
impl Default for Loud {
    fn default() -> Loud {
        println!("made");
        Loud(42)
    }
}
#[derive(Default, Debug)]
struct Both {
    cell: LazyCell<Loud>,
    lock: LazyLock<Loud>,
}
trait Kind {
    fn kind(&self) -> &'static str;
}
impl<T, F> Kind for LazyCell<T, F> {
    fn kind(&self) -> &'static str {
        "cell"
    }
}

fn main() {
    let cell: LazyCell<Mutex<Loud>> = <_>::default();
    let lock: LazyLock<Mutex<Loud>> = Default::default();
    println!("{cell:?} {lock:?}");
    cell.lock().unwrap().0 += 1;
    lock.lock().unwrap().0 += 2;
    println!("{cell:?} {lock:?}");
    println!("{}", cell.kind());

    let both = Both::default();
    println!("{both:?}");
    println!("{:?} {:?}", *both.cell, both.lock.0);
    println!("{both:#?}");

    let a = LazyCell::<Loud>::default();
    let b = LazyLock::<Loud>::default();
    println!("{} {}", a.0, LazyLock::force(&b).0);

    let bad: LazyCell<i32> = LazyCell::new(|| panic!("no"));
    let worse: LazyLock<i32> = LazyLock::new(|| panic!("never"));
    for _ in 0..2 {
        println!("{}", catch_unwind(AssertUnwindSafe(|| *bad)).is_err());
        println!("{}", catch_unwind(AssertUnwindSafe(|| *worse)).is_err());
    }
}
