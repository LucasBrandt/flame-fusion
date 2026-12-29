// Associated types of a trait implemented for text in all sorts of boxes, by way of each other.
trait Arb: Sized { type St: Default + std::fmt::Debug; fn arb() -> Self::St { Default::default() } } type For<A> = <A as Arb>::St; #[derive(Default, Debug)] struct Map<S, T>(S, std::marker::PhantomData<T>);
impl<A: Arb> Arb for std::panic::AssertUnwindSafe<A> { type St = Map<A::St, i8>; } impl Arb for Box<str> { type St = Map<For<String>, Self>; } impl Arb for std::rc::Rc<str> { type St = Map<For<String>, Self>; } impl Arb for u8 { type St = u8; } impl Arb for String { type St = &'static str; } impl<A: Arb> Arb for Vec<A> { type St = Map<A::St, u8>; } impl<A: Arb> Arb for Box<A> { type St = Map<A::St, u16>; }
fn any<A: Arb>() -> A::St { A::arb() }
fn main() {  println!("{:?}", any::<String>()); println!("{:?}", any::<Box<str>>()); println!("{:?}", any::<Vec<String>>()); println!("{:?}", any::<std::rc::Rc<str>>()); println!("{:?}", any::<Box<String>>()); }
