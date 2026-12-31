// An `impl Tr` can be called where Tr is a Fn.
trait HasAssocType { type Inner; }
impl HasAssocType for () { type Inner = i32; }
trait Tr<I, T>: Fn(I) -> Option<T> {}
impl<I, T, Q: Fn(I) -> Option<T>> Tr<I, T> for Q {}
fn f<T: HasAssocType>() -> impl Tr<T, T::Inner> where T::Inner: Default { |_| Some(T::Inner::default()) }
fn g<T, Y>(f: impl Tr<T, Y>) -> impl Tr<T, Y> { f }
fn main() { println!("{:?}", g(f())(())); let h = f::<()>(); println!("{:?}", h(())); }
