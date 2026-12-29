// Traits with a parameter as trait objects, wrappers with impls of their own, methods told apart by what they give.
use std::fmt::Debug; use std::any::Any; use std::collections::{HashMap, BTreeMap}; use std::rc::Rc;
trait Tr<T> { fn go(&self, x: T) -> String; fn who(&self) -> &'static str; }
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)] struct S(u8);
impl Tr<u8> for S { fn go(&self, x: u8) -> String { format!("u8 {}", x) } fn who(&self) -> &'static str { "8" } }
impl Tr<u16> for S { fn go(&self, x: u16) -> String { format!("u16 {}", x) } fn who(&self) -> &'static str { "16" } }
impl<T: Debug> Tr<T> for Vec<T> { fn go(&self, x: T) -> String { format!("{:?} {:?}", self, x) } fn who(&self) -> &'static str { "vec" } }
trait Shape { fn area(&self) -> f64; fn boxed(&self) -> Box<dyn Shape>; } impl Shape for S { fn area(&self) -> f64 { 1.0 } fn boxed(&self) -> Box<dyn Shape> { Box::new(self.clone()) } } impl Shape for Box<dyn Shape> { fn area(&self) -> f64 { (**self).area() + 10.0 } fn boxed(&self) -> Box<dyn Shape> { (**self).boxed() } } impl Shape for Rc<S> { fn area(&self) -> f64 { 100.0 } fn boxed(&self) -> Box<dyn Shape> { Box::new(self.clone()) } } impl<'a> Shape for &'a S { fn area(&self) -> f64 { 1000.0 } fn boxed(&self) -> Box<dyn Shape> { (*self).boxed() } } impl<T: Shape> Shape for Option<T> { fn area(&self) -> f64 { self.as_ref().map_or(0.0, |s| s.area() + 0.5) } fn boxed(&self) -> Box<dyn Shape> { self.as_ref().unwrap().boxed() } }
fn a8(x: &dyn Tr<u8>) -> String { format!("{} {}", x.go(1), x.who()) } fn a16(x: &dyn Tr<u16>) -> String { format!("{} {}", x.go(2), x.who()) }
fn area(s: impl Shape) -> f64 { s.area() }
trait Conv<T> { fn conv(&self) -> T; } impl Conv<u8> for S { fn conv(&self) -> u8 { 8 } } impl Conv<String> for S { fn conv(&self) -> String { "s".into() } } impl Conv<Vec<u8>> for S { fn conv(&self) -> Vec<u8> { vec![1] } } impl Conv<Vec<u16>> for S { fn conv(&self) -> Vec<u16> { vec![16] } } impl Conv<Option<u8>> for S { fn conv(&self) -> Option<u8> { Some(8) } } impl Conv<Option<u16>> for S { fn conv(&self) -> Option<u16> { None } }
fn main() {
    let s = S(1); println!("{} {}", a8(&s), a16(&s)); println!("{} {}", a8(&vec![7u8]), a16(&vec![7u16])); let both: (Box<dyn Tr<u8>>, Box<dyn Tr<u16>>) = (Box::new(S(1)), Box::new(S(1))); println!("{} {}", both.0.who(), both.1.who());
    println!("{} {} {} {} {}", area(S(1)), area(Box::new(S(1)) as Box<dyn Shape>), area(Rc::new(S(1))), area(&s), area(Some(Some(S(1))))); let l: Vec<Box<dyn Shape>> = vec![Box::new(S(1)), Box::new(Rc::new(S(1))), Box::new(Some(S(2))), Box::new(Box::new(S(1)) as Box<dyn Shape>)]; println!("{:?}", l.iter().map(|x| x.area()).collect::<Vec<_>>()); println!("{:?}", l.iter().map(|x| x.boxed().area()).collect::<Vec<_>>());
    let x: Vec<u16> = s.conv(); let y: Vec<u8> = s.conv(); let z: Option<u16> = s.conv(); let w: Option<u8> = s.conv(); println!("{:?} {:?} {:?} {:?} {}", x, y, z, w, Conv::<String>::conv(&s));
    let v: Vec<Box<dyn Any>> = vec![Box::new(Some(1u8)), Box::new(Some(1u16)), Box::new(vec![1u8]), Box::new(vec!["a"]), Box::new(Rc::new(1u8)), Box::new(1u8), Box::new(Box::new(1u8)), Box::new([1u8, 2]), Box::new((1u8, 2u16))];
    println!("{:?}", v.iter().map(|b| (b.is::<Option<u8>>(), b.is::<Vec<u8>>(), b.is::<u8>(), b.is::<Box<u8>>(), b.is::<Rc<u8>>(), b.is::<[u8; 2]>(), b.is::<(u8, u8)>())).collect::<Vec<_>>());
    let mut m: HashMap<Option<S>, u8> = HashMap::new(); m.insert(Some(S(1)), 1); m.insert(None, 2); println!("{:?} {:?}", m.get(&Some(S(1))), m[&None]); let b: BTreeMap<Vec<S>, Rc<S>> = [(vec![S(2)], Rc::new(S(1))), (vec![S(1), S(3)], Rc::new(S(2)))].into(); println!("{:?} {:?}", b, b.get(&[S(2)][..]));
}
