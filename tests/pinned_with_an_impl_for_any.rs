use std::pin::Pin;
trait Show {
    fn show(&self) -> String;
}
impl Show for i32 {
    fn show(&self) -> String {
        format!("i32 {self}")
    }
}
impl<P: std::ops::Deref<Target = i32>> Show for Pin<P> {
    fn show(&self) -> String {
        format!("pin {}", **self)
    }
}
fn main() {
    let e: Box<dyn Show> = Box::new(Box::pin(5));
    println!("{}", e.show());
    let r: &dyn Show = &Box::pin(3);
    println!("{}", r.show());
    let p = Box::pin(4);
    let r: &dyn Show = &p;
    println!("{}", r.show());
}
