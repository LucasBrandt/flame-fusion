// A Box of a number that goes into an `Rc::new` as a trait object is itself the object, with the impl of a Box, also in a
// program that asks where such numbers are.
use std::any::Any;
use std::rc::Rc;
use std::sync::Arc;

trait Named {
    fn name(&self) -> String;
    fn full(&self) -> String { format!("full {}", self.name()) }
}
impl Named for i32 {
    fn name(&self) -> String { format!("i32 {}", self) }
}
impl Named for char {
    fn name(&self) -> String { format!("char {}", self) }
}
impl<T: Named> Named for Box<T> {
    fn name(&self) -> String { format!("box of {}", (**self).name()) }
}
impl<T: Named + ?Sized> Named for &T {
    fn name(&self) -> String { format!("ref to {}", (**self).name()) }
    fn full(&self) -> String { format!("whole ref to {}", (**self).full()) }
}

fn main() {
    let first = Box::new(5);
    let place: *const i32 = &*first;
    let moved = first;
    println!("{}", place == &*moved as *const i32);

    let x: Box<Rc<dyn Named>> = Box::new(Rc::new(Box::new(-7)));
    println!("{}, {}, {}, {}", x.name(), (&x).name(), x.full(), (&&x).name());
    let y: Rc<dyn Named> = Rc::new(Box::new('c'));
    println!("{}, {}", y.name(), [&y].iter().map(|e| e.full()).collect::<String>());
    let y: Arc<dyn Named> = Arc::new(Box::new(Box::new('d')));
    println!("{}, {}", y.name(), y.full());
    let y: Box<dyn Named> = Box::new(moved);
    println!("{}, {}", y.name(), y.full());
    let y: &dyn Named = &Box::new(3);
    println!("{}, {}", y.name(), y.full());
    let y: Rc<dyn Named> = Rc::new(&4);
    println!("{}, {}", y.name(), y.full());
    let y: Rc<dyn Any> = Rc::new(Box::new(8));
    println!("{:?} {:?}", y.downcast_ref::<Box<i32>>(), y.downcast_ref::<i32>());
    println!("{:?}", y.downcast::<Box<i32>>());
}
