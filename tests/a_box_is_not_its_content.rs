// Where a Box is and where what it holds is.
fn at<T>(x: &T) -> usize { x as *const T as usize }
fn u(x: &u32) -> usize { x as *const u32 as usize }
fn c(x: &Box<u32>) -> &u32 { x }
fn main() { let x = Box::new(4u32); println!("{} {} {}", u(&x) == at(&*x), at(c(&x)) == at(&*x), u(&x) == at(&x)); }
