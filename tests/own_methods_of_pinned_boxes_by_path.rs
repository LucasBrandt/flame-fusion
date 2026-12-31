use std::pin::Pin;
trait Own {
    fn get(&self) -> &'static str;
}
impl Own for Pin<Box<i32>> {
    fn get(&self) -> &'static str {
        "pin"
    }
}
impl Own for Box<i32> {
    fn get(&self) -> &'static str {
        "box"
    }
}
impl Own for i32 {
    fn get(&self) -> &'static str {
        "i32"
    }
}
fn a<T: Own>(t: T) {
    println!("{} {}", Own::get(&t), t.get());
}
fn b<T: Own>(t: T) {
    let r = &t;
    println!("{} {} {}", T::get(r), <T as Own>::get(r), (&r).get());
}
fn main() {
    a(Box::pin(1));
    a(Box::new(1));
    a(1);
    b(Box::pin(1));
    b(Box::new(1));
    b(1);
    let p = Box::pin(1);
    println!("{} {} {}", Own::get(&p), p.get(), Own::get(&*p));
}
