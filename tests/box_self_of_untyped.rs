trait Dbl { fn double(self: Box<Self>) -> usize; } impl Dbl for usize { fn double(self: Box<usize>) -> usize { *self * 2 } } impl Dbl for String { fn double(self: Box<Self>) -> usize { self.len() * 2 } }
fn main() { let x: Box<_> = Box::new(3); println!("{}", x.double()); println!("{}", Box::new(String::from("abc")).double()); let b: Box<dyn Dbl> = Box::new(4usize); println!("{}", b.double()); }
