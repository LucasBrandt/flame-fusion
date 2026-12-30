// Types that are one and the same thing in Ruby, each with impls, names, TypeIds and downcasts of its own.
use std::any::{type_name, type_name_of_val, TypeId, Any}; use std::pin::Pin; use std::rc::Rc; use std::sync::Arc; use std::sync::atomic::*; use std::collections::HashMap; use std::cell::Cell;
trait K { const N: &'static str; fn k(&self) -> &'static str { Self::N } }
impl K for i32 { const N: &'static str = "i32"; } impl K for u8 { const N: &'static str = "u8"; }
impl<T: K> K for Rc<T> { const N: &'static str = "rc"; } impl<T: K> K for Arc<T> { const N: &'static str = "arc"; }
impl<T: K> K for Box<T> { const N: &'static str = "box"; } impl<T: K> K for Pin<Box<T>> { const N: &'static str = "pinbox"; }
impl<T: K> K for Pin<&mut T> { const N: &'static str = "pinmut"; } impl<T: K> K for &T { const N: &'static str = "ref"; } impl<T: K> K for &mut T { const N: &'static str = "mut"; }
impl K for AtomicU8 { const N: &'static str = "au8"; } impl K for AtomicI32 { const N: &'static str = "ai32"; } impl K for AtomicBool { const N: &'static str = "abool"; }
impl<T: K> K for Cell<T> { const N: &'static str = "cell"; } impl<T: K, U: K> K for (T, U) { const N: &'static str = T::N; } impl<T: K, const M: usize> K for [T; M] { const N: &'static str = "arr"; }
impl<T: K> K for [T] { const N: &'static str = "slice"; } impl<T: K> K for Vec<T> { const N: &'static str = "vec"; } impl<T: K> K for Option<T> { const N: &'static str = "opt"; }
impl K for dyn Any { const N: &'static str = "any"; } impl K for dyn Any + Send { const N: &'static str = "anysend"; } impl K for fn(i32) -> i32 { const N: &'static str = "fn"; }
fn id<T: K + 'static>(x: T) -> (String, TypeId) { (format!("{} {} {}", T::N, x.k(), type_name::<T>()), TypeId::of::<T>()) }
fn no<T: K + 'static>(x: T) -> (String, TypeId) { (format!("{} {}", T::N, x.k()), TypeId::of::<T>()) }
fn main() {
    let all = vec![id(1), id(1u8), id(Rc::new(1)), id(Arc::new(1)), id(Box::new(1)), id(Box::pin(1)), id(Box::new(Rc::new(1u8))), id(Rc::new(Box::new(1u8))), id(Arc::new(Rc::new(1))), no(AtomicU8::new(1)), no(AtomicI32::new(1)), no(AtomicBool::new(true)), id(Cell::new(1)), id(Cell::new(1u8)), id((1, 2u8)), id((1u8, 2)), id([1, 2]), id([1, 2, 3]), id(vec![1]), id(Some(Box::new(1))), id(Some(1)), id(&1), id(i32::abs as fn(i32) -> i32)];
    for (i, a) in all.iter().enumerate() { println!("{} {:?}", a.0, all.iter().position(|b| b.1 == a.1) == Some(i)); }
    let mut x = 5; { let mut p = Pin::new(&mut x); println!("{} {}", p.k(), p.as_mut().k()); } let r = &mut x; println!("{} {}", (&&*r).k(), K::k(&r));
    let anys: Vec<Box<dyn Any>> = vec![Box::new(1), Box::new(Box::new(1)), Box::new(Rc::new(1)), Box::new(Arc::new(1)), Box::new(Box::pin(1)), Box::new(AtomicU8::new(3)), Box::new(AtomicBool::new(false)), Box::new([1u8; 2]), Box::new(vec![1u8]), Box::new("a"), Box::new("a".to_string())];
    for a in &anys { println!("{}{}{}{}{}{}{}{}{}{}", a.is::<i32>() as u8, a.is::<Box<i32>>() as u8, a.is::<Rc<i32>>() as u8, a.is::<Arc<i32>>() as u8, a.is::<Pin<Box<i32>>>() as u8, a.is::<AtomicU8>() as u8, a.is::<AtomicBool>() as u8, a.is::<[u8; 2]>() as u8, a.is::<Vec<u8>>() as u8, a.is::<&str>() as u8); }
    println!("{} {}", <dyn Any as K>::N, <dyn Any + Send as K>::N);
    let mut m: HashMap<TypeId, &str> = HashMap::new(); m.insert(TypeId::of::<Rc<i32>>(), "rc"); m.insert(TypeId::of::<Arc<i32>>(), "arc"); m.insert(TypeId::of::<Box<i32>>(), "box"); m.insert(TypeId::of::<i32>(), "i32"); println!("{} {:?}", m.len(), m[&TypeId::of::<Arc<i32>>()]);
    println!("{} {} {}", type_name_of_val(&Box::pin(1)), type_name_of_val(&Cell::new(1u16)), type_name_of_val(&(1, Arc::new(2u8), Some(Box::new('a')))));
}
