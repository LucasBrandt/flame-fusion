#![allow(dead_code)]
mod li {
use std::any::type_name as n; struct S0; type Al<X> = (X, fn(X, &X)); type A1<'a, X> = fn(&'a X, X) -> &'a X; type A0<'a> = &'a str;
pub fn main() {
    println!("{}", n::<fn(&u8) -> &mut &u8>());
    println!("{}", n::<fn(&u8) -> (S0, &mut &u8)>());
    println!("{}", n::<fn(&u8, fn(&u8)) -> &u8>());
    println!("{}", n::<fn(&u8, fn(u8)) -> &u8>());
    println!("{}", n::<fn(A0) -> A0>());
    println!("{}", n::<fn(A1<&S0>)>());
    println!("{}", n::<fn(A1<'_, S0>, Al<&u8>)>());
    println!("{}", n::<fn(&u8) -> A1<&S0>>());
    println!("{}", n::<fn(Option<&u8>, *const fn(&u8)) -> &str>());
}
}
mod lj {
use std::any::type_name as n; use std::pin::Pin; trait T1<'a> {} #[allow(dead_code)] struct W<T: ?Sized>(Box<T>);
trait T3<X: ?Sized> {}
pub fn main() {
    println!("{}", n::<fn(&*mut dyn T1<'static>)>()); println!("{}", n::<fn(&u8, *mut dyn T1<'_>)>()); println!("{}", n::<for<'l> fn(&'l u8, *mut dyn T1<'l>)>());
    println!("{}", n::<dyn for<'l> T3<Pin<&'l mut *mut dyn T1<'l>>>>()); println!("{}", n::<fn(&W<dyn T1<'static>>)>()); println!("{}", n::<fn(&Option<Box<dyn T1<'static>>>)>());
    println!("{}", n::<fn(&(u8, *const dyn T1<'static>))>()); println!("{}", n::<fn(&[Box<dyn T1<'static>>])>()); println!("{}", n::<fn(&&dyn T1<'static>)>()); println!("{}", n::<fn(&Pin<Box<dyn T1<'static>>>)>());
    println!("{}", n::<fn(&*const *const dyn T1<'static>)>()); println!("{}", n::<fn(Pin<&dyn T1<'static>>)>()); println!("{}", n::<fn(&'static &dyn T1<'static>)>());
    println!("{}", n::<fn(&(dyn Fn() + Send))>()); println!("{}", n::<fn(&*mut dyn Fn())>());
}
}
mod lk {
use std::any::type_name as n; trait T1<'a> {} type A1<'a, X> = fn(&'a X, X) -> &'a X;
pub fn main() {
    println!("{}", n::<for<'l> fn(A1<'static, &mut dyn T1<'l>>, &'l u8)>());
    println!("{}", n::<for<'l> fn(A1<'static, &'l mut dyn T1<'l>>, &'l u8)>());
    println!("{}", n::<for<'l> fn(A1<'static, &'l mut dyn T1<'static>>, &'l u8)>());
    println!("{}", n::<fn(A1<'static, &mut dyn T1<'static>>)>());
    println!("{}", n::<fn(A1<'static, &mut dyn Send>)>());
}
}
mod ll {
use std::any::{type_name as n, Any, TypeId}; trait St: 'static {} trait Sub: St {} trait Sa: Any {} trait Li<'a>: 'a {} trait L2<'a, 'b>: 'b {} trait Pl {} trait W2<X>: Pl where Self: 'static {} trait Bo<'a>: 'a + 'static {} trait Up<'x>: Li<'x> {}
pub fn main() {
    println!("{}", n::<fn(&dyn Any)>()); println!("{}", n::<fn(&dyn St)>()); println!("{}", n::<fn(&dyn Sub)>()); println!("{}", n::<fn(&dyn Sa)>()); println!("{}", n::<fn(&dyn Pl)>());
    println!("{}", n::<for<'x> fn(&dyn Li<'x>)>()); println!("{}", n::<for<'x> fn(Box<dyn Li<'x>>)>()); println!("{}", n::<fn(&dyn Li<'static>)>()); println!("{}", n::<for<'x, 'y> fn(Box<dyn L2<'x, 'y>>)>()); println!("{}", n::<for<'x> fn(Box<dyn L2<'x, 'static>>)>());
    println!("{}", n::<fn(&dyn W2<u8>)>()); println!("{}", n::<for<'x> fn(&dyn Bo<'x>)>()); println!("{}", n::<fn(&(dyn Any + Send))>()); println!("{}", n::<for<'x> fn(Box<dyn Up<'x>>)>());
    println!("{} {}", TypeId::of::<for<'x> fn(Box<dyn Li<'x>>)>() == TypeId::of::<for<'x> fn(Box<dyn Li<'x> + 'x>)>(), TypeId::of::<fn(&dyn Any)>() == TypeId::of::<fn(&(dyn Any + 'static))>());
}
}
mod lm {
use std::any::TypeId as I; trait Li<'a>: 'a {} trait L2<'a, 'b>: 'b {} trait Up<'x>: Li<'x> {} trait U3<'b, 'c>: Clone0 + L2<'c, 'b> {} trait Clone0 {}
pub fn main() {
    println!("{} {}", I::of::<for<'x, 'y> fn(&'y dyn Li<'x>)>() == I::of::<for<'x, 'y> fn(&'y (dyn Li<'x> + 'x))>(), I::of::<for<'x, 'y> fn(&'y dyn Li<'x>)>() == I::of::<for<'x, 'y> fn(&'y (dyn Li<'x> + 'y))>());
    println!("{} {}", I::of::<for<'x> fn(Box<dyn Li<'x>>)>() == I::of::<for<'x> fn(Box<dyn Li<'x> + 'x>)>(), I::of::<for<'x> fn(Box<dyn Li<'x>>)>() == I::of::<for<'x> fn(Box<dyn Li<'x> + 'static>)>());
    println!("{} {}", I::of::<for<'y> fn(&'y dyn Li<'static>)>() == I::of::<for<'y> fn(&'y (dyn Li<'static> + 'static))>(), I::of::<for<'y> fn(&'y dyn Up<'static>)>() == I::of::<for<'y> fn(&'y (dyn Up<'static> + 'static))>());
    println!("{} {}", I::of::<for<'y> fn(&'y dyn U3<'static, 'y>)>() == I::of::<for<'y> fn(&'y (dyn U3<'static, 'y> + 'static))>(), I::of::<for<'y> fn(&'y dyn U3<'y, 'static>)>() == I::of::<for<'y> fn(&'y (dyn U3<'y, 'static> + 'y))>());
}
}
mod ln {
use std::any::{Any, TypeId}; fn id<T: Any>(_: &T) -> TypeId { TypeId::of::<T>() } fn f(x: &u8) -> u8 { *x } fn g(x: u8) -> u8 { x }
pub fn main() { println!("{}", id(&(g as fn(_) -> _)) == TypeId::of::<fn(u8) -> u8>()); println!("{}", id(&(f as fn(_) -> _)) == TypeId::of::<fn(&u8) -> u8>()); }
}
fn main() { li::main(); lj::main(); lk::main(); ll::main(); lm::main(); ln::main(); }
