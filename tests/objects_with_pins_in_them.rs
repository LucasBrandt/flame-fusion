// A trait object of a type with a Pin in it: the methods are those of that very type.
use std::pin::Pin;
trait W { fn w(&self) -> String; } impl W for i32 { fn w(&self) -> String { "i".into() } }
impl<T: W + ?Sized> W for Box<T> { fn w(&self) -> String { format!("b{}", (**self).w()) } } impl<T: W> W for &mut T { fn w(&self) -> String { format!("m{}", (**self).w()) } } impl<P> W for Pin<P> { fn w(&self) -> String { "pin".into() } }
struct H<T>(T); impl<T: W> W for H<T> { fn w(&self) -> String { format!("h({})", self.0.w()) } }
fn main() { let x: Box<dyn W> = Box::new(H(Box::pin(1))); println!("{}", x.w()); let x: Box<dyn W> = Box::new(H(Box::new(1))); println!("{}", x.w()); let mut n = 1; let x: Box<dyn W> = Box::new(H(Pin::new(&mut n))); println!("{}", x.w()); let mut n = 1; let x: Box<dyn W> = Box::new(H(&mut n)); println!("{}", x.w()); }
