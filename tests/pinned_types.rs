use std::any::{Any, TypeId, type_name}; use std::pin::Pin; use std::ops::*;
type P = Pin<Box<i32>>; type S = dyn std::fmt::Debug + Send; struct W<T>(T); trait Tr {} type TS = Box<dyn Tr + Send + Sync>;
fn n<T: ?Sized>() -> &'static str { type_name::<T>() } fn of<T: 'static>(_: &T) -> (&'static str, TypeId) { (type_name::<T>(), TypeId::of::<T>()) }
fn same<A: 'static + ?Sized, B: 'static + ?Sized>() -> bool { TypeId::of::<A>() == TypeId::of::<B>() }
struct G<T>(std::marker::PhantomData<T>); impl<T> G<T> { fn name() -> &'static str { type_name::<T>() } fn full(&self) -> &'static str { type_name::<Self>() } }
fn main() {
 println!("{} {}", n::<P>(), n::<S>()); println!("{}", n::<TS>()); println!("{}", n::<W<Pin<&mut i32>>>());
 println!("{} {} {}", same::<P, Box<i32>>(), same::<S, dyn std::fmt::Debug>(), same::<P, Pin<Box<i32>>>()); println!("{}", same::<dyn std::fmt::Debug + Send, dyn Send + std::fmt::Debug>());
 let p = Box::pin(5); println!("{}", of(&p).0); let q: Box<dyn std::fmt::Debug + Send> = Box::new(1); println!("{}", of(&q).0); println!("{}", of(&p).1 == of(&Box::new(5)).1);
 println!("{} {}", G::<P>::name(), G::<S2>(std::marker::PhantomData).full());
 let a: Box<dyn Any> = Box::new(p); println!("{} {}", a.is::<Box<i32>>(), a.is::<P>()); println!("{}", a.downcast::<Pin<Box<i32>>>().is_ok());
}
type S2 = Box<dyn Any + Send>;
