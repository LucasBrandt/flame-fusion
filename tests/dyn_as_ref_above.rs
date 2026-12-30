// The same as a supertrait.
trait Doc: AsRef<[u8]> + std::fmt::Debug { fn id(&self) -> i32 { 1 } }
impl Doc for Vec<u8> {} impl Doc for String {} impl Doc for &str {}
fn f(d: &dyn Doc) -> usize { let b: &[u8] = d.as_ref(); println!("{:?}", b); d.as_ref().len() }
fn main() { println!("{} {} {}", f(&vec![1u8]), f(&String::from("abc")), f(&"xy")); let b: Box<dyn Doc> = Box::new("q"); println!("{:?} {}", (*b).as_ref(), b.id()); }
