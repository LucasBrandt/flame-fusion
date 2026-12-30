// Functions without a self, of types that lead to a Box.
trait A { fn name() -> String; fn me(&self) -> String { Self::name() } }
impl A for i64 { fn name() -> String { "i64".to_string() } }
impl<T: A + ?Sized> A for Box<T> { fn name() -> String { format!("box<{}>", T::name()) } }
impl<T: A> A for &T { fn name() -> String { format!("ref<{}>", T::name()) } }
fn n<T: A>() -> String { T::name() }
fn v<T: A>(_: T) -> String { T::name() }
fn main() { println!("{}", n::<&Box<i64>>()); let b = Box::new(2); println!("{}", v(&b)); println!("{}", v(&&b)); println!("{}", (&b).me()); println!("{}", (&&b).me()); println!("{}", <&&Box<i64>>::name()); println!("{}", <&Box<&i64>>::name()); println!("{}", <&Box<Box<i64>>>::name()); }
