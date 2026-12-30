// `<Two as Add<_>>::Output`, of which only the argument says what is added, and a method of what comes out.
use std::marker::PhantomData;
use std::ops::Add;
struct End;
struct Bit<H, B>(PhantomData<(H, B)>);
struct I;
struct O;
trait Num { const N: usize; }
impl Num for End { const N: usize = 0; }
impl<H: Num> Num for Bit<H, O> { const N: usize = 2 * H::N; }
impl<H: Num> Num for Bit<H, I> { const N: usize = 2 * H::N + 1; }
macro_rules! adds { ($($g:ident)*; $a:ty, $b:ty => $c:ty; $($w:tt)*) => { impl<$($g),*> Add<$b> for $a where $($w)* { type Output = $c; fn add(self, _: $b) -> $c { unreachable!() } } }; }
type Sum<A, B> = <A as Add<B>>::Output;
type Next<A> = <A as Add<Bit<End, I>>>::Output;
adds!(H B; Bit<H, B>, End => Bit<H, B>;);
adds!(; End, End => End;);
adds!(H B; End, Bit<H, B> => Bit<H, B>;);
adds!(H K; Bit<H, O>, Bit<K, O> => Bit<Sum<H, K>, O>; H: Add<K>);
adds!(H K; Bit<H, I>, Bit<K, O> => Bit<Sum<H, K>, I>; H: Add<K>);
adds!(H K; Bit<H, O>, Bit<K, I> => Bit<Sum<H, K>, I>; H: Add<K>);
adds!(H K; Bit<H, I>, Bit<K, I> => Bit<Next<Sum<H, K>>, O>; H: Add<K>, Sum<H, K>: Add<Bit<End, I>>);

struct List<T, N>(Vec<T>, PhantomData<N>);
trait Sized2 { fn size(&self) -> usize; }
impl<T, N: Num> Sized2 for List<T, N> { fn size(&self) -> usize { N::N } }
trait Join<T, M> { type Rest; type Output: Sized2; fn join(self, rest: Self::Rest) -> Self::Output; }
impl<T, N: Num, M: Num> Join<T, M> for List<T, N> where N: Add<M>, Sum<N, M>: Num {
    type Rest = List<T, M>;
    type Output = List<T, Sum<N, M>>;
    fn join(mut self, rest: List<T, M>) -> Self::Output { self.0.extend(rest.0); List(self.0, PhantomData) }
}
trait Longer<T> { type Out; fn push(self, t: T) -> Self::Out; }
impl<T, N: Num + Add<Bit<End, I>>> Longer<T> for List<T, N> where Next<N>: Num {
    type Out = List<T, Next<N>>;
    fn push(mut self, t: T) -> Self::Out { print!("{}+1 ", N::N); self.0.push(t); List(self.0, PhantomData) }
}
type One = Bit<End, I>;
type Two = Bit<One, O>;
type Three = Bit<One, I>;
fn list<N: Num>(all: &[i32]) -> List<i32, N> { assert_eq!(all.len(), N::N); List(all.to_vec(), PhantomData) }

fn main() {
    let a = list::<Two>(&[1, 2]).join(list::<Three>(&[3, 4, 5])).push(6);
    println!("{:?} {}", a.0, a.size());
    let b = list::<Three>(&[1, 2, 3]).join(list::<Three>(&[4, 5, 6]));
    let c = b.push(7).join(list::<One>(&[8])).push(9);
    println!("{:?} {}", c.0, c.size());
}
