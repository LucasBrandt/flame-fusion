// refused: a LinkedList inside of a
use std::collections::LinkedList;
#[derive(Debug)] struct K(i32);
impl PartialEq for K { fn eq(&self, o: &K) -> bool { self.0 == o.0 } fn ne(&self, o: &K) -> bool { println!("ne"); self.0 != o.0 } }
#[derive(Debug, PartialEq)] struct H { l: LinkedList<K> }
fn main() { let a = H { l: LinkedList::from([K(1)]) }; println!("{}", a == a); }
