macro_rules! v { ($v:tt) => {{ let de = Conv::<u8>::conv($v); go(de) }}; (-$v:tt) => {{ let de = Conv::<u8>::conv(-$v); go(de) }} }
use std::marker::PhantomData;
trait Conv<E> { type D; fn conv(self) -> Self::D; }
struct SD<T, E>(T, PhantomData<E>);
macro_rules! im { ($($t:ty)*) => { $(impl<E> Conv<E> for $t { type D = SD<$t, E>; fn conv(self) -> SD<$t, E> { SD(self, PhantomData) } })* } }
im!(i8 u8 i32 i64 f32 f64 bool String);
trait Show { fn show(self) -> String; }
impl<T: std::fmt::Debug, E: std::fmt::Debug + Default> Show for SD<T, E> { fn show(self) -> String { format!("{:?} {:?} {}", self.0, E::default(), std::any::type_name::<T>()) } }
fn go<S: Show>(s: S) -> String { s.show() }
fn main() {
    println!("{} | {} | {}", v!((String::from("x"))), v!(true), v!(-17));
    println!("{} {}", v!(5), v!(1.5));
}
