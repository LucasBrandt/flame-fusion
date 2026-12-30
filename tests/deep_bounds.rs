// Bounds that follow from fifty others. And a type-level sum, where a wrong no would end in a `()`.
use std::marker::PhantomData;
struct S<T>(PhantomData<T>); struct Z;
trait Even { const N: u32; } trait Tr { fn go() -> u32 { 1 } }
impl Even for Z { const N: u32 = 0; } impl<T: Even> Even for S<S<T>> { const N: u32 = T::N + 2; }

impl Tr for Z {}
trait Say { fn say(&self) -> String; } impl<T: std::fmt::Debug> Say for T { fn say(&self) -> String { format!("<{:?}>", self) } }
macro_rules! deep { () => { Z }; (x $($r:tt)*) => { S<S<deep!($($r)*)>> }; }
trait Add<B> { type Out; } impl<B> Add<B> for Z { type Out = B; } impl<A: Add<B>, B> Add<B> for S<A> { type Out = S<<A as Add<B>>::Out>; }
trait Count { fn count() -> u32; } impl Count for Z { fn count() -> u32 { 0 } } impl<T: Count> Count for S<T> { fn count() -> u32 { 1 + T::count() } }
fn sum<A: Add<B, Out: Count>, B>() -> u32 { <A as Add<B>>::Out::count() }
fn main() {
    println!("{}", sum::<deep!(x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x), deep!(x x x)>()); println!("{} {} {}", Z::go(), vec![vec![1]].say(), <deep!(x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x x)>::N); }
