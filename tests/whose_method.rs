use std::time::Duration;
trait P: Sized { fn pop(self) -> i32 { 9 } } impl P for String {}
trait F { fn fmt(&self) -> i32; } impl F for Duration { fn fmt(&self) -> i32 { 4 } }

fn main() { println!("{}", String::from("ab").pop()); println!("{:?}", <(i32, i32)>::from([1, 2])); println!("{:?}", Iterator::max([1, 3, 2].iter())); println!("{}", Duration::from_secs(1).fmt());
 }
