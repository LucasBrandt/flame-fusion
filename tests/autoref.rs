use std::fmt::Display;
trait Describe { fn describe(&self) -> String; fn own(self) -> String where Self: Sized { "own".into() } }
impl<T: Display + ?Sized> Describe for &T { fn describe(&self) -> String { format!("&{}", self) } }
impl Describe for String { fn describe(&self) -> String { format!("string {self}") } fn own(self) -> String { "string own".into() } }
fn g<T: Describe>(x: &T) -> String { x.describe() }
fn h<T: Describe>(x: &[T]) -> String { x.iter().map(|x| x.describe()).collect() }
fn main() {
    let s = String::from("a");
    let r = &s;
    println!("{} {} {}", r.describe(), s.describe(), (&r).describe());
    println!("{} {}", g(&s), h(&[s.clone()]));
    println!("{} {}", r.own(), s.own());
}
