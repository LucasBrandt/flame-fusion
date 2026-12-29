trait Mf<T> { type Out; fn call(&mut self, t: T) -> Self::Out; } struct Cons;
macro_rules! cons { ($_A:ident, $_B:ident, ) => (); ($A:ident, $($B:ident,)*) => ( cons!($($B,)*); #[allow(non_snake_case)] impl<$($B),*, X> Mf<(($($B,)*), X)> for Cons { type Out = ($($B,)* X, ); fn call(&mut self, (($($B,)*), X): (($($B,)*), X)) -> Self::Out { ($($B,)* X, ) } } ); }
cons!(A, B, C, D, E,);
struct Map<I, F> { iter: I, f: F }
impl<I: Iterator, R> Iterator for Map<I, R> where R: Mf<I::Item> { type Item = R::Out; fn next(&mut self) -> Option<R::Out> { self.iter.next().map(|i| self.f.call(i)) } }
fn cons_tuples<I: IntoIterator>(i: I) -> Map<I::IntoIter, Cons> { Map { iter: i.into_iter(), f: Cons } }
fn main() { println!("{:?}", Cons.call(((1, 'a'), true))); println!("{:?}", Cons.call(((1, 'a', "x"), 2.5)));
  for (r, c, l) in cons_tuples(vec![((0, 'x'), true), ((1, 'y'), false)]) { println!("{r}{c}{}", if l { '+' } else { '-' }); }
  let v: Vec<_> = cons_tuples(cons_tuples(vec![((0, 1), 2), ((3, 4), 5)]).map(|t| (t, 9u8))).collect(); println!("{v:?}"); }
