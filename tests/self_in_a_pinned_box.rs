use std::pin::Pin;
use std::rc::Rc;
struct Foo(u8);
impl Foo {
    fn in_box(self: Pin<Box<Self>>) -> u8 { self.0 }
    fn in_rc(self: Pin<Rc<Self>>) -> u8 { self.0 }
}
fn main() {
    println!("{}", Box::pin(Foo(3)).in_box());
}
