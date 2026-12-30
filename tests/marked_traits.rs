use std::marker::PhantomData;
use std::pin::Pin;
struct H<X: ?Sized>(PhantomData<X>);
trait No {
    fn s(&self) -> u8 {
        0
    }
    fn y(&self) -> u8 {
        0
    }
}
impl<X: ?Sized> No for H<X> {}
impl<X: ?Sized + Send> H<X> {
    fn s(&self) -> u8 {
        1
    }
}
impl<X: ?Sized + Unpin> H<X> {
    fn y(&self) -> u8 {
        1
    }
}
trait B {
    type D;
}
struct W<D>(Pin<Box<dyn B<D = D> + Send>>);
struct W2<D>(Pin<Box<dyn B<D = D> + Send + 'static>>);
trait Sup: B {}
macro_rules! t { ($($t:ty),*) => { $( let h = H::<$t>(PhantomData); println!("{} {}{}", stringify!($t), h.s(), h.y()); )* } }
struct Q;
impl Q {
    fn new<T: B + Send + 'static>(_: T) -> Self {
        Q
    }
}
trait R {
    fn r(self) -> u8;
}
impl<X: B> R for (u8, X)
where
    X: Send,
{
    fn r(self) -> u8 {
        1
    }
}
struct Bd(W<u8>);
impl B for Bd {
    type D = u8;
}
impl B for W<u8> {
    type D = u8;
}
fn main() {
    t!(
        W<u8>,
        W2<u8>,
        Pin<Box<dyn B<D = u8> + Send>>,
        Bd,
        Option<Bd>
    );
}
