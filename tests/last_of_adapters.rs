// `last` and `count` of fuse() and skip() are those of what is under them: a chain then goes through both halves before it lets go of anything.
use std::iter;
#[derive(Debug, Clone)] struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0) } }
fn ds(n: i32) -> Vec<D> { (0..n).map(D).collect() }
struct G(i32); impl Iterator for G { type Item = D; fn next(&mut self) -> Option<D> { self.0 -= 1; print!("g "); if self.0 == 3 || self.0 < 0 { None } else { Some(D(self.0 + 10)) } } } impl Drop for G { fn drop(&mut self) { print!("~G ") } }
fn chain() -> impl Iterator<Item = D> { iter::repeat_with(|| D(5)).take(1).chain(ds(2)) }
macro_rules! all { ($($e:expr),*) => { $( print!("{}: ", stringify!($e)); { let r = $e; print!("{r:?} "); } println!("|"); )* } }
fn fold_back(n: i32) { let mut i = It(3).peekable(); if n > 0 { i.next(); } i.peek(); print!("{} ", i.rfold(0, |a, x| { print!("f "); a + x.0 })); let mut i = It(2).peekable(); i.peek(); println!("{:?}|", i.by_ref().rev().map(|x| x.0).collect::<Vec<_>>()); }
struct It(i32); impl Drop for It { fn drop(&mut self) { print!("~It ") } } impl Iterator for It { type Item = D; fn next(&mut self) -> Option<D> { self.0 -= 1; if self.0 < 0 { None } else { Some(D(self.0)) } } } impl DoubleEndedIterator for It { fn next_back(&mut self) -> Option<D> { self.next() } }
fn main() {
  fold_back(0); fold_back(1);
  all!(chain().last(), chain().fuse().last(), chain().skip(1).last(), chain().skip(0).last(), chain().skip(2).last(), chain().skip(9).last(), chain().fuse().count(), chain().skip(1).count(), chain().peekable().last(), chain().map(|x| x).last(), chain().take(2).last(), chain().take(9).last(), chain().inspect(|_| ()).last(), chain().fuse().skip(1).fuse().last());
  all!(G(3).last(), G(6).last(), G(6).fuse().last(), G(6).skip(1).last(), G(6).skip(5).last(), G(6).fuse().count(), G(6).skip(1).count(), G(3).chain(G(2)).fuse().last(), G(3).skip(2).chain(G(6)).last(), G(2).fuse().skip(1).last(), G(6).step_by(2).last(), G(3).zip(ds(5)).last(), G(3).enumerate().last(), G(3).flat_map(|x| ds(x.0 - 9)).last(), G(3).flat_map(|x| ds(x.0 - 9)).fuse().last(), G(3).flat_map(|x| ds(x.0 - 9)).skip(1).last());
  all!({ let mut i = G(6).fuse(); i.next(); i.next(); i.next(); i.last() }, { let mut i = G(6).fuse(); i.next(); i.by_ref().last() }, { let mut i = chain().skip(1); i.next(); i.last() }, { let mut i = chain().skip(1); i.next(); i.next(); i.count() }, ds(3).into_iter().skip(1).last(), ds(3).into_iter().fuse().last(), ds(3).iter().skip(1).last().cloned(), ds(2).into_iter().rev().fuse().last(), ds(2).into_iter().cycle().take(3).last());
}
