// refused: which guard it is decides whose method this is, and all guards are one type here
use std::cell::{Ref, RefCell, RefMut};

trait Kind {
    fn kind(&self) -> &'static str;
}
impl<T> Kind for Ref<'_, T> {
    fn kind(&self) -> &'static str {
        "Ref"
    }
}
impl<T> Kind for RefMut<'_, T> {
    fn kind(&self) -> &'static str {
        "RefMut"
    }
}

fn main() {
    let c = RefCell::new(1);
    println!("{}", c.borrow().kind());
    println!("{}", c.borrow_mut().kind());
}
