// what a call leaves open: closures, iterators of trait objects, generic structs with holes, defaults
use std::collections::*; use std::fmt::{Debug, Display}; use std::marker::PhantomData; use std::ops::*; use std::rc::Rc; use std::cell::RefCell;
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)] struct V2<T> { x: T, y: T }
impl<T> From<(T, T)> for V2<T> { fn from((x, y): (T, T)) -> Self { V2 { x, y } } }
impl<T> From<[T; 2]> for V2<T> { fn from([x, y]: [T; 2]) -> Self { V2 { x, y } } }
impl<T> From<V2<T>> for (T, T) { fn from(v: V2<T>) -> Self { (v.x, v.y) } }
impl<T: Mul<Output = T> + Copy> Mul<T> for V2<T> { type Output = V2<T>; fn mul(self, k: T) -> V2<T> { V2 { x: self.x * k, y: self.y * k } } }
impl<T: Mul<Output = T> + Add<Output = T> + Copy> Mul for V2<T> { type Output = T; fn mul(self, o: V2<T>) -> T { self.x * o.x + self.y * o.y } }
fn norm<T>(v: impl Into<V2<T>>) -> T where V2<T>: Mul<Output = T> + Copy { let v = v.into(); v * v }
fn line<T, P: Into<V2<T>>>(pts: impl IntoIterator<Item = P>) -> Vec<V2<T>> { pts.into_iter().map(|p| p.into()).collect() }
struct Cache<K, V, F: Fn(&K) -> V> { f: F, m: RefCell<BTreeMap<K, Rc<V>>> }
impl<K: Ord + Clone, V, F: Fn(&K) -> V> Cache<K, V, F> { fn new(f: F) -> Self { Cache { f, m: Default::default() } } fn get(&self, k: impl Into<K>) -> Rc<V> { let k = k.into(); if let Some(v) = self.m.borrow().get(&k) { return v.clone(); } let v = Rc::new((self.f)(&k)); self.m.borrow_mut().insert(k, v.clone()); v } }
trait Codec { type Item; fn decode(&self, s: &str) -> Option<Self::Item>; }
struct Num<T>(PhantomData<T>); impl<T: std::str::FromStr> Codec for Num<T> { type Item = T; fn decode(&self, s: &str) -> Option<T> { s.trim().parse().ok() } }
struct Csv<C>(C); impl<C: Codec> Codec for Csv<C> { type Item = Vec<C::Item>; fn decode(&self, s: &str) -> Option<Self::Item> { s.split(',').map(|p| self.0.decode(p)).collect() } }
struct Both<A, B>(A, B); impl<A: Codec, B: Codec> Codec for Both<A, B> { type Item = (A::Item, B::Item); fn decode(&self, s: &str) -> Option<Self::Item> { let (a, b) = s.split_once(':')?; Some((self.0.decode(a)?, self.1.decode(b)?)) } }
fn num<T>() -> Num<T> { Num(PhantomData) }
fn run<C: Codec>(c: C, s: &str) -> Option<C::Item> { c.decode(s) }
fn fold_all<T, A: Default, F>(it: impl IntoIterator<Item = T>, f: F) -> A where F: Fn(&mut A, T) { let mut a = A::default(); for x in it { f(&mut a, x); } a }
fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C { move |x| g(f(x)) }
fn group<K: Ord, T, R: Default + Extend<T>>(it: impl IntoIterator<Item = T>, key: impl Fn(&T) -> K) -> BTreeMap<K, R> { let mut m: BTreeMap<K, R> = BTreeMap::new(); for x in it { m.entry(key(&x)).or_default().extend(Some(x)); } m }
fn largest<T: PartialOrd + Copy, I>(it: I) -> Option<T> where I: IntoIterator<Item = T> { it.into_iter().fold(None, |a, x| match a { Some(m) if m >= x => Some(m), _ => Some(x) }) }
fn main() {
    println!("{} {} {}", norm((3, 4)), norm([1.5, 2.0]), norm(V2 { x: 2u8, y: 3 }));
    println!("{:?}", line([(1, 2), (3, 4)])); println!("{:?}", line(vec![[0.5, 1.5]]));
    let t: (i32, _) = V2 { x: 1, y: 2 }.into(); println!("{t:?} {:?}", V2::from([1, 2]) * 3); println!("{:?}", V2::from((1.0, 2.0)) * V2 { x: 3.0, y: 4.0 });
    let c = Cache::new(|s: &String| s.len()); println!("{} {} {}", c.get("abc"), c.get(String::from("abc")), c.m.borrow().len());
    println!("{:?} {:?}", run(num::<u8>(), "7"), run(Csv(num::<f32>()), "1,2.5"));
    println!("{:?} {:?}", run(Both(num::<i8>(), Csv(num::<char>())), "-3:a,b"), run(Csv(num::<i8>()), "1,x"));
    let r: Option<(u64, Vec<String>)> = run(Both(num(), Csv(num())), "5:a,b"); println!("{r:?}");
    let n: usize = fold_all(["a", "bc"], |a, s| *a += s.len()); println!("{n}");
    let v: Vec<_> = fold_all(1..4, |a: &mut Vec<_>, x| a.push(x * x)); println!("{v:?}"); println!("{:?}", fold_all("hello".chars(), |m: &mut BTreeMap<_, _>, c| *m.entry(c).or_insert(0) += 1));
    println!("{} {}", compose(|x: i32| x + 1, |y| y as f64 / 2.0)(4), compose(str::len, |n| "x".repeat(n))("abc"));
    let g: BTreeMap<_, Vec<_>> = group(1..8, |x| x % 3); println!("{g:?}"); let g: BTreeMap<bool, String> = group("aBcD".chars(), |c| c.is_uppercase()); println!("{g:?}"); println!("{:?}", group::<_, _, HashSet<_>>([1, 1], |_| ()));
    println!("{:?} {:?} {:?}", largest([1.5, 0.5]), largest("hey".chars()), largest(Vec::<u8>::new()));
}
