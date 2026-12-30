use std::any::Any; use std::fmt::{Debug, Display}; use std::error::Error;
trait A { fn mine(&self) -> u8 { 1 } fn by_mut(&mut self) -> bool; }
impl A for dyn Any { fn by_mut(&mut self) -> bool { self.is::<i32>() } }
impl A for dyn Any + Send { fn by_mut(&mut self) -> bool { self.is::<u8>() } fn mine(&self) -> u8 { 2 } }
impl A for dyn Error { fn by_mut(&mut self) -> bool { self.to_string().len() > 2 } }
impl A for dyn Display { fn by_mut(&mut self) -> bool { self.to_string().len() > 2 } }
impl A for dyn Debug { fn by_mut(&mut self) -> bool { format!("{self:?}").len() > 2 } }
impl A for dyn Fn(i32) -> i32 { fn by_mut(&mut self) -> bool { self(1) > 2 } }
impl A for dyn Iterator<Item = u8> { fn by_mut(&mut self) -> bool { self.next().is_some() } }
fn f(x: &mut dyn Any) { println!("{} {}", x.mine(), x.by_mut()); }
fn main() {
    f(&mut 1); f(&mut "a");
    let mut b: Box<dyn Any> = Box::new(1); println!("{} {}", b.mine(), (*b).by_mut());
    let mut b: Box<dyn Any + Send> = Box::new(1u8); println!("{} {}", b.mine(), b.by_mut());
    let mut b: Box<dyn Error> = "abc".into(); println!("{} {}", b.mine(), b.by_mut());
    let mut b: Box<dyn Display> = Box::new(1); println!("{} {}", b.mine(), b.by_mut());
    let mut b: Box<dyn Debug> = Box::new("a"); println!("{} {}", b.mine(), b.by_mut());
    let mut b: Box<dyn Fn(i32) -> i32> = Box::new(|x| x + 2); println!("{} {}", b.mine(), b.by_mut());
    let mut b: Box<dyn Iterator<Item = u8>> = Box::new(vec![1].into_iter()); println!("{} {}", b.mine(), b.by_mut());
}
