// What is there without a `use` can be given other names by one.
use String as Text; use Vec as List; use Some as Got; use Option as Maybe; use Box as Boxed;
use vec as listed;
use u8 as Byte;
use Clone as Copies;
use i64 as Wide;
fn twice<T: Copies>(t: &T) -> (T, T) { (t.clone(), t.clone()) }
mod inner { pub use std::string::String as Inner; pub use Result as Outcome; }
use inner::{Inner, Outcome};
fn give(x: Byte) -> Outcome<Text, Inner> { if x > 1 { Ok(Text::from("a")) } else { Err(Inner::new()) } }
fn main() {
    let v: List<Byte> = List::new();
    let m: Maybe<Wide> = Got(3);
    println!("{:?} {:?} {:?} {:?} {:?} {:?}", v, m, listed![1, 2], twice(&Boxed::new(1)), give(2), give(1));
    println!("{} {}", Wide::MAX, Byte::from_str_radix("11", 2).unwrap());
}
