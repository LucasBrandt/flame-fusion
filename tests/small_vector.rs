use std::ops::{Deref, DerefMut, Index, IndexMut};
use std::slice::SliceIndex;
trait Array { type Item; }
impl<T> Array for [T; 2] { type Item = T; }
struct SV<A: Array> { v: Vec<A::Item> }
struct IntoIt<A: Array> { data: SV<A> }
impl<A: Array> Deref for SV<A> { type Target = [A::Item]; fn deref(&self) -> &[A::Item] { &self.v } }
impl<A: Array> DerefMut for SV<A> { fn deref_mut(&mut self) -> &mut [A::Item] { &mut self.v } }
impl<A: Array, I: SliceIndex<[A::Item]>> Index<I> for SV<A> { type Output = I::Output; fn index(&self, i: I) -> &I::Output { &(**self)[i] } }
impl<A: Array, I: SliceIndex<[A::Item]>> IndexMut<I> for SV<A> { fn index_mut(&mut self, i: I) -> &mut I::Output { &mut (&mut **self)[i] } }
impl<'a, A: Array> From<&'a [A::Item]> for SV<A> where A::Item: Clone { fn from(s: &'a [A::Item]) -> Self { s.iter().cloned().collect() } }
impl<A: Array> std::iter::FromIterator<A::Item> for SV<A> { fn from_iter<I: IntoIterator<Item = A::Item>>(i: I) -> Self { SV { v: i.into_iter().collect() } } }
impl<A: Array> Iterator for IntoIt<A> { type Item = A::Item; fn next(&mut self) -> Option<A::Item> { self.data.v.pop() } }
impl<A: Array> IntoIterator for SV<A> { type IntoIter = IntoIt<A>; type Item = A::Item; fn into_iter(mut self) -> Self::IntoIter { self.v.reverse(); IntoIt { data: self } } }
impl<'a, A: Array> IntoIterator for &'a SV<A> { type IntoIter = std::slice::Iter<'a, A::Item>; type Item = &'a A::Item; fn into_iter(self) -> Self::IntoIter { self.iter() } }
impl<'a, A: Array> IntoIterator for &'a mut SV<A> { type IntoIter = std::slice::IterMut<'a, A::Item>; type Item = &'a mut A::Item; fn into_iter(self) -> Self::IntoIter { self.iter_mut() } }
impl<A: Array + Clone> Clone for IntoIt<A> where A::Item: Clone { fn clone(&self) -> IntoIt<A> { SV::from(self.data.v.as_slice()).into_iter() } }
struct D(u8);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let mut s: SV<[u8; 2]> = SV::from(&[1u8, 2, 3][..]);
    s[0] = 9; s[1..].reverse();
    println!("{:?} {} {:?}", &s[..], s[1], &s[..=1]);
    for x in &mut s { *x += 1; }
    for x in &s { print!("{} ", x); }
    let it = s.into_iter();
    println!("{:?} {:?}", it.clone().collect::<Vec<_>>(), it.count());
    let mut d: SV<[D; 2]> = SV { v: vec![D(1), D(2)] };
    unsafe { std::ptr::drop_in_place(&mut d[..]); d.v.set_len(0); }
    println!("end");
}
