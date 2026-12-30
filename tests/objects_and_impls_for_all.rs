use std::fmt::Debug;
trait Q { fn q(&self) -> String; fn r(&self) -> String { "default".into() } } impl<T: ?Sized + Debug> Q for T { fn q(&self) -> String { format!("{:?} {}", self, std::any::type_name::<T>()) } }
trait P: Debug { fn p(&self) -> String; } impl<T: ?Sized + Debug> P for T { fn p(&self) -> String { format!("{:?} {}", self, std::any::type_name::<T>()) } }
trait M { type A: ?Sized; } impl<T: ?Sized> M for T { type A = T; } trait S { fn s(&self) -> i32; } impl S for i32 { fn s(&self) -> i32 { 1 } } impl S for <dyn S as M>::A where Self: 'static { fn s(&self) -> i32 { 2 } }
fn f<T: Q + ?Sized>(t: &T) -> String { t.q() } fn g<T: P + ?Sized>(t: &T) -> String { t.p() } fn h<T: S + ?Sized>(t: &T) -> i32 { t.s() }
fn main() { let q: &dyn Q = &1; println!("{} {} {}", q.q(), f(q), q.r()); let p: &dyn P = &2u8; println!("{} {}", p.p(), g(p)); println!("{:?} {}", p, f(p)); println!("{}", h(&1 as &dyn S)); let b: Box<dyn P> = Box::new("x"); println!("{} {}", b.p(), g(&*b)); println!("{}", g(&b)); }
