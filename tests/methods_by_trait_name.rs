// `<P as Named>::get(&p)`: the method of that trait, next to one of its own and next to those of other traits.
use std::collections::HashMap;
#[derive(Clone, Debug, PartialEq)] struct P { x: u8 }
trait Shape { fn name(&self) -> String; fn clone(&self) -> u8 { 3 } }
impl Shape for P { fn name(&self) -> String { "P".into() } }
trait Named { const N: u8; fn new() -> Self; fn get(&self) -> u8 { Self::N } }
impl P { fn new() -> P { P { x: 1 } } fn get(&self) -> u8 { 100 } fn next(&mut self) -> u8 { 77 } fn fmt(&self) {} }
impl Named for P { const N: u8 = 4; fn new() -> P { P { x: 9 } } }
impl Iterator for P { type Item = u8; fn next(&mut self) -> Option<u8> { if self.x < 5 { self.x += 1; Some(self.x) } else { None } } }
struct G<T>(T);
impl<T> G<T> { fn from(_: T) -> u8 { 1 } fn default() -> u8 { 2 } }
impl<T: Default> Default for G<T> { fn default() -> G<T> { G(T::default()) } }
impl<T> From<T> for G<T> { fn from(t: T) -> G<T> { G(t) } }
fn main() {
    println!("{:?} {:?} {} {}", <P as Named>::new(), P::new(), <P as Named>::get(&P::new()), P::new().get());
    println!("{:?} {} {}", <P as Clone>::clone(&P::new()), <P as Shape>::clone(&P::new()), <P as Shape>::name(&P::new()));
    println!("{:?} {} {:?}", <P as Iterator>::next(&mut P::new()), P::new().next(), 0);
    println!("{} {}", <G<u8> as Default>::default().0, G::<u8>::default());
    println!("{} {}", <G<u8> as From<u8>>::from(6).0, G::<u8>::from(6));
    println!("{:?}", <HashMap<u8, u8> as Default>::default());
    println!("{:?}", <Vec<u8> as Extend<u8>>::extend(&mut vec![1], [2]));
    println!("{}", <f64 as Into<f64>>::into(1.5) + <f64 as From<f32>>::from(0.5));
    println!("{:?} {:?}", <u8 as Ord>::max(1, 2), <f64>::max(1.0, 2.0));
    println!("{:?}", <str as ToString>::to_string("a") + <char as ToString>::to_string(&'b').as_str());
    println!("{:?}", <[u8] as AsRef<[u8]>>::as_ref(&[1, 2]));
    println!("{:?}", <Vec<u8> as IntoIterator>::into_iter(vec![3, 4]).rev().collect::<Vec<_>>());
    println!("{:?}", <&mut Vec<u8> as IntoIterator>::into_iter(&mut vec![3, 4]).map(|x| { *x += 1; *x }).collect::<Vec<_>>());
    println!("{:?}", <&HashMap<u8, u8> as IntoIterator>::into_iter(&HashMap::from([(1, 2)])).next());
}
