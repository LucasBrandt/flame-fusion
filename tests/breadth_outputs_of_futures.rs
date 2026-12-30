use std::collections::HashMap; use std::hash::{BuildHasherDefault, BuildHasher}; use std::future::{Future, IntoFuture}; use std::pin::Pin; use std::task::*;
#[derive(Default)] struct IM<K, V, S = std::hash::RandomState> { m: Vec<(K, V)>, s: S }
impl<K, V> IM<K, V> { fn new() -> Self { Self::with(0, <_>::default()) } } impl<K, V, S> IM<K, V, S> { fn with(_n: usize, s: S) -> Self { println!("{}", size_of::<S>()); IM { m: Vec::new(), s } } }
impl<K: PartialEq, V1: PartialEq<V2>, V2, S1, S2> PartialEq<IM<K, V2, S2>> for IM<K, V1, S1> { fn eq(&self, o: &IM<K, V2, S2>) -> bool { self.m.len() == o.m.len() } }
struct Bucket<K, V> { key: K, v: V }
fn equal<'a, K: Eq, V>(key: &'a K, e: &'a [Bucket<K, V>]) -> impl Fn(&usize) -> bool + use<'a, K, V> { move |&i| K::eq(key, &e[i].key) }
fn pf<T, F: FnMut(&mut Context<'_>) -> Poll<T>>(f: F) -> PF<F> { println!("{}", size_of::<T>()); PF(f) } struct PF<F>(F); impl<F> Unpin for PF<F> {}
impl<T, F: FnMut(&mut Context<'_>) -> Poll<T>> Future for PF<F> { type Output = T; fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> { (self.0)(cx) } }
enum MD<F: Future> { F(F), D(F::Output), G } impl<F: Future + Unpin> Unpin for MD<F> {} fn md<F: IntoFuture>(f: F) -> MD<F::IntoFuture> { MD::F(f.into_future()) }
impl<F: Future> MD<F> { fn take(self: Pin<&mut Self>) -> Option<F::Output> { unsafe { let s = self.get_unchecked_mut(); match std::mem::replace(s, MD::G) { MD::D(o) => Some(o), _ => None } } } }
impl<F: Future> Future for MD<F> { type Output = (); fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> { unsafe { let s = self.get_unchecked_mut(); match s { MD::F(f) => { let r = std::task::ready!(Pin::new_unchecked(f).poll(cx)); *s = MD::D(r); Poll::Ready(()) } _ => Poll::Ready(()) } } } }
struct Map<Fut, F> { f: Fut, g: Option<F> } trait Ext: Future { fn map<U, F: FnOnce(Self::Output) -> U>(self, g: F) -> Map<Self, F> where Self: Sized { Map { f: self, g: Some(g) } } } impl<T: ?Sized + Future> Ext for T {}
trait FnOnce1<A> { type Output; fn call1(self, a: A) -> Self::Output; } impl<T, A, R> FnOnce1<A> for T where T: FnOnce(A) -> R { type Output = R; fn call1(self, a: A) -> R { self(a) } }
impl<Fut: Future, F, T> Future for Map<Fut, F> where F: FnOnce1<Fut::Output, Output = T> { type Output = T; fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> { unsafe { let s = self.get_unchecked_mut(); Pin::new_unchecked(&mut s.f).poll(cx).map(|x| s.g.take().unwrap().call1(x)) } } }
async fn double(x: i32) -> i32 { x * 2 }
fn main() {
    let a: IM<u8, u8> = IM::new(); let b: IM<u8, u8> = IM::new(); println!("{}", a == b);
    let l = [Bucket { key: "a", v: 1u8 }]; println!("{} {}", equal(&"a", &l)(&0), l[0].v);
    let mut h: HashMap<u8, u8, BuildHasherDefault<std::hash::DefaultHasher>> = <_>::default(); h.insert(1, 2); println!("{h:?} {}", h.hasher().hash_one(1) == h.hasher().hash_one(1));
    let mut cx = Context::from_waker(Waker::noop());
    let (mut x, mut y) = (md(double(1)), md(double(2).map(|x| x as i64 + 1)));
    let mut j = pf(move |cx| { let mut all = true; let mut x = unsafe { Pin::new_unchecked(&mut x) }; let mut y = unsafe { Pin::new_unchecked(&mut y) }; all &= x.as_mut().poll(cx).is_ready(); all &= y.as_mut().poll(cx).is_ready(); if all { Poll::Ready((x.take().unwrap(), y.take().unwrap())) } else { Poll::Pending } });
    println!("{:?}", Pin::new(&mut j).poll(&mut cx));
}
