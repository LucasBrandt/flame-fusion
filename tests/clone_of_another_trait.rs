// A trait of the program with a `clone`, on a type that has a Clone from std.
#[derive(Clone, Debug)] struct P { x: u8 }
trait Shape { fn clone(&self) -> u8 { 3 } }
impl Shape for P { }
struct Q; impl Shape for Q { fn clone(&self) -> u8 { 4 } }
fn dup<T: Clone + Shape>(t: &T) -> (T, u8) { (<T as Clone>::clone(t), <T as Shape>::clone(t)) }
fn main() {
    println!("{:?}", <P as Clone>::clone(&P { x: 1 }));
    println!("{:?}", Clone::clone(&P { x: 1 }));
    println!("{:?}", <P as Shape>::clone(&P { x: 1 }));
    println!("{:?}", dup(&P { x: 1 }));
    println!("{:?}", <P as ToOwned>::to_owned(&P { x: 1 }));
}
