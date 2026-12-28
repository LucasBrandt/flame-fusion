struct Zip<T> { t: T }
macro_rules! z { ($($B:ident),*) => { #[allow(non_snake_case)] impl<$($B),*> Iterator for Zip<($($B,)*)> where $($B: Iterator,)* { type Item = ($($B::Item,)*);
 fn next(&mut self) -> Option<Self::Item> { let ($(ref mut $B,)*) = self.t; $(let $B = match $B.next() { None => return None, Some(elt) => elt };)* Some(($($B,)*)) }
 fn size_hint(&self) -> (usize, Option<usize>) { let sh = (usize::MAX, None); let ($(ref $B,)*) = self.t; $(let sh = (sh.0.min($B.size_hint().0), sh.1.or($B.size_hint().1));)* sh } } } }
z!(A); z!(A, B); z!(A, B, C);
fn main() { let mut a = Zip { t: (0..2, "ab".chars(), vec![1u8, 2].into_iter()) }; println!("{:?} {:?}", a.size_hint(), a.next()); let b = Zip { t: (0..3, 5..7) }; println!("{:?}", b.collect::<Vec<_>>()); }
