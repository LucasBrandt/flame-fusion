#[derive(Clone, Debug)] struct Zip<T> { t: T } fn multizip<T, U>(t: U) -> Zip<T> where Zip<T>: From<U> + Iterator { Zip::from(t) }
macro_rules! z { ($($B:ident),*) => ( #[allow(non_snake_case)] impl<$($B: IntoIterator),*> From<($($B,)*)> for Zip<($($B::IntoIter,)*)> { fn from(t: ($($B,)*)) -> Self { let ($($B,)*) = t; Zip { t: ($($B.into_iter(),)*) } } }
 #[allow(non_snake_case)] impl<$($B),*> Iterator for Zip<($($B,)*)> where $($B: Iterator,)* { type Item = ($($B::Item,)*); fn next(&mut self) -> Option<Self::Item> { let ($(ref mut $B,)*) = self.t; $(let $B = match $B.next() { None => return None, Some(e) => e };)* Some(($($B,)*)) } } ) }
z!(A); z!(A, B); z!(A, B, C);
fn main() { for (a, b) in multizip((vec![1, 2], ["x", "y"])) { println!("{a}{b}"); } println!("{:?}", multizip((0.., "ab".chars(), [2.5, 3.5].iter())).collect::<Vec<_>>()); for (a,) in multizip((vec!["one"],)) { println!("{a}"); } }
