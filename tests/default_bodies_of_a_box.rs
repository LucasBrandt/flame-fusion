// What an impl for Box leaves to the trait is asked of the Box, by a reference to it as well.
trait A { fn name() -> String; fn me(&self) -> String { Self::name() } fn own(&self) -> String; }
impl A for i64 { fn name() -> String { "i64".to_string() } fn own(&self) -> String { "i".into() } }
impl<T: A + ?Sized> A for Box<T> { fn name() -> String { format!("box<{}>", T::name()) } fn own(&self) -> String { "b".into() } }
trait C { fn c(&self) -> String; } impl C for i64 { fn c(&self) -> String { "i".into() } } impl<T: C> C for Box<T> { fn c(&self) -> String { "b".into() } } impl<T: C> C for &T { fn c(&self) -> String { "r".into() } }
fn main() { let b = Box::new(2i64); println!("{}", b.me()); println!("{}", (&b).me()); println!("{}", (&b).own()); println!("{}", (&&b).me()); println!("{}", (&b).c()); println!("{}", b.c()); println!("{}", (*b).me()); let s = Box::new("x".len() as i64); let r = &s; println!("{} {}", r.me(), r.own()); }
