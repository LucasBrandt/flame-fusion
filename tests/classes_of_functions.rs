// A `Box<dyn Fn()>` and a `Box<fn()>` make two types of whatever holds one, or takes one.
use std::any::TypeId;
use std::fmt::{self, Display};
use std::mem::size_of;
struct Holder<T>(T);
impl<T: 'static> Display for Holder<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {}", size_of::<T>(), TypeId::of::<T>() == TypeId::of::<fn(Box<fn()>)>())
    }
}
impl<T: 'static> PartialEq for Holder<T> {
    fn eq(&self, _: &Self) -> bool { TypeId::of::<T>() == TypeId::of::<fn(Box<fn()>)>() }
}
fn one(f: Box<dyn Fn()>) { f() }
fn two(f: Box<fn()>) { f() }
fn say() { println!("said") }
fn main() {
    let all: Vec<Box<dyn Display>> = vec![Box::new(Holder(one as fn(Box<dyn Fn()>))), Box::new(Holder(two as fn(Box<fn()>))), Box::new(Holder(Box::new(say as fn()))), Box::new(Holder(Box::new(say) as Box<dyn Fn()>))];
    for x in &all { println!("{x}"); }
    println!("{} {}", vec![Holder(one as fn(Box<dyn Fn()>))] == vec![Holder(one as fn(Box<dyn Fn()>))], vec![Holder(two as fn(Box<fn()>))] == vec![Holder(two as fn(Box<fn()>))]);
}
