// Printing what is behind a trait object, in a program that also asks how big it is.
use std::fmt::*; use std::any::Any;
#[derive(Debug, Clone, Copy)] struct P(i32);
trait T: Any + Debug { fn f(&self) -> i32 { 1 } } impl T for P {} trait N: Debug {} impl N for P {} impl N for i32 {}
fn main() { let p = P(1); let d: &dyn Debug = &p; println!("{d:?} {}", std::mem::size_of_val(d)); let d: &dyn Debug = &5u8; println!("{d:?} {}", std::mem::size_of_val(d)); 
 let a: &dyn Any = &p; println!("{a:?} {:?}", a.downcast_ref::<P>()); let t: &dyn T = &p; println!("{t:?} {}", t.f()); let n: &dyn N = &p; println!("{n:?} {}", std::mem::size_of_val(n)); let n: Vec<Box<dyn N>> = vec![Box::new(p), Box::new(3)]; println!("{n:?}"); let a: Vec<Box<dyn Any>> = vec![Box::new(p), Box::new(3)]; println!("{a:?}"); let s: Box<dyn Any + Send> = Box::new(1); println!("{s:?}"); }
