// Parameters of an impl that only a chain of `Out = X` in its bounds settles, in any order, and about other types than parameters.
use std::marker::PhantomData;
struct Zero;
struct Next<T>(PhantomData<T>);
type One = Next<Zero>;
type Two = Next<One>;
struct List<H, T>(PhantomData<H>, PhantomData<T>);
struct End;
trait Num { const N: i32; }
impl Num for Zero { const N: i32 = 0; }
impl<T: Num> Num for Next<T> { const N: i32 = T::N + 1; }
trait Minus<B> { type Out; }
impl<A> Minus<Zero> for A { type Out = A; }
impl<A: Minus<B>, B> Minus<Next<B>> for Next<A> { type Out = <A as Minus<B>>::Out; }
trait At<I> { type Out; }
impl<H, T> At<Zero> for List<H, T> { type Out = H; }
impl<H, T: At<I>, I> At<Next<I>> for List<H, T> { type Out = <T as At<I>>::Out; }

// The I-th from the back of three: `Two - I` is said last, and what depends on it first.
trait Back<I> { type Out; fn get() -> i32; }
impl<I, H, T, Place, Found> Back<I> for List<H, T>
where
    Found: Num,
    List<H, T>: At<Place, Out = Found>,
    Two: Minus<I, Out = Place>,
{
    type Out = Next<Found>;
    fn get() -> i32 { Found::N * 10 }
}

// The same for an iterator and a function, whose types come from another bound.
trait Run { fn run(self) -> String; }
struct Job<S, F>(S, F);
trait Source { type Item; fn all(&self) -> Vec<Self::Item>; }
impl Source for u8 { type Item = char; fn all(&self) -> Vec<char> { (b'a'..b'a' + self).map(|c| c as char).collect() } }
impl<S, F, X, Y> Run for Job<S, F> where F: Fn(X) -> Y, Y: std::fmt::Debug, S: Source<Item = X>, X: Clone {
    fn run(self) -> String { let mut out: Vec<Y> = Vec::new(); for x in self.0.all() { out.push((self.1)(x.clone())); } format!("{:?}", out) }
}

type Three = List<Next<Two>, List<Two, List<One, End>>>;
fn main() {
    println!("{} {} {}", <Three as Back<Zero>>::get(), <Three as Back<One>>::get(), <Three as Back<Two>>::get());
    println!("{} {}", <<Three as Back<Zero>>::Out as Num>::N, <<Three as Back<Two>>::Out as Num>::N);
    println!("{}", Job(3u8, |c: char| (c, c as u32)).run());
}
