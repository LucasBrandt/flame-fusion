use std::fmt::Debug;
trait Q { fn q(&self) -> String; } impl<T: ?Sized + Debug> Q for T { fn q(&self) -> String { format!("{:?} {} {}", self, std::any::type_name::<T>(), std::mem::size_of_val(self)) } }
trait P: Debug { fn p(&self) -> i32; } impl P for u8 { fn p(&self) -> i32 { 1 } } #[derive(Debug)] struct S(u32); impl P for S { fn p(&self) -> i32 { 2 } }
fn f<T: Q + ?Sized>(t: &T) -> String { t.q() }
fn main() { let p: &dyn P = &2u8; println!("{} {}", f(p), p.q()); let s: Box<dyn P> = Box::new(S(1)); println!("{}", s.q()); println!("{}", (*s).q()); println!("{}", f(&*s)); println!("{} {}", 5i32.q(), S(1).q()); println!("{}", p.p() + s.p()); println!("{} {}", "ab".q(), [1, 2][..].q()); }
