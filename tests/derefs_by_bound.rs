use std::ops::{Deref, DerefMut, Index}; use std::rc::Rc; use std::sync::{Arc, Mutex}; use std::path::*; use std::ffi::*;
fn target<P: Deref>(p: &P) -> &P::Target { p }
fn first<P>(p: P) -> <P::Target as IntoFirst>::Out where P: Deref, P::Target: IntoFirst { p.first_of() }
trait IntoFirst { type Out; fn first_of(&self) -> Self::Out; }
impl<T: Clone> IntoFirst for [T] { type Out = T; fn first_of(&self) -> T { self[0].clone() } }
impl IntoFirst for str { type Out = char; fn first_of(&self) -> char { self.chars().next().unwrap() } }
impl IntoFirst for i32 { type Out = i64; fn first_of(&self) -> i64 { *self as i64 * 2 } }
fn total<T: Copy + std::iter::Sum<T>>(p: impl Deref<Target = [T]>) -> T { p.iter().copied().sum() }
fn bump<T: Copy + std::ops::AddAssign>(mut p: impl DerefMut<Target = [T]>, by: T) { for x in p.iter_mut() { *x += by; } }
fn count<S: Deref<Target = str>>(s: S) -> usize { s.chars().count() }
fn same<T: PartialEq, P: Deref<Target = T>, Q: Deref<Target = T>>(p: P, q: Q) -> bool { *p == *q }
fn as_u<U: Copy + Into<f64>>(x: impl AsRef<[U]>) -> f64 { x.as_ref().iter().map(|&u| u.into()).sum() }
fn fill<U: Clone>(mut x: impl AsMut<[U]>, u: U) -> usize { let s = x.as_mut(); s.fill(u); s.len() }
fn inner<T: ?Sized + std::fmt::Debug>(x: impl AsRef<T>) -> String { format!("{:?}", x.as_ref()) }
fn max_of<U: Ord + Copy, X: AsRef<[U]> + ?Sized>(x: &X) -> Option<U> { x.as_ref().iter().copied().max() }
fn nth<C: Index<usize, Output = T>, T: Copy>(c: &C, i: usize) -> T { c[i] }
fn main() {
    println!("{:?} {:?} {:?}", target(&vec![1, 2]), target(&String::from("s")), target(&Rc::new(5)));
    println!("{:?} {:?} {:?} {:?}", first(vec!['a']), first(String::from("xy")), first(Box::new(4)), first(&[Some(1)][..]));
    println!("{:?} {:?} {:?} {:?}", first(Rc::<[u8]>::from([7])), first(Arc::<str>::from("z")), first(&8), first(std::borrow::Cow::Borrowed("cow")));
    println!("{} {} {}", total(vec![1.5, 2.5]), total(&[1u8, 2][..]), total(Box::<[i64]>::from([4, 5])));
    let mut v = vec![1.0f32, 2.0]; bump(&mut v[..], 0.5); println!("{v:?}");
    println!("{} {} {}", count("abc"), count(String::from("ab")), count(Rc::<str>::from("a")));
    println!("{} {}", same(&1, Box::new(1)), same(Rc::new("a".to_string()), &"b".to_string()));
    println!("{} {} {} {}", as_u([1.5, 2.0]), as_u(vec![1u8, 2]), as_u("ab"), as_u(&&[1i32][..]));
    println!("{} {}", as_u(String::from("a")), as_u(vec![0.5f32].into_boxed_slice()));
    let mut a = [0u8; 3]; println!("{}", fill(&mut a, 7)); println!("{a:?}"); println!("{}", fill(vec!['x'; 2], 'y'));
    println!("{} {} {}", inner::<str>("s"), inner::<[u8]>("s"), inner::<Path>("p/q"));
    println!("{} {}", inner::<OsStr>("p"), inner::<[i32]>(vec![1]));
    println!("{:?} {:?} {:?}", max_of("hello"), max_of(&[3, 1]), max_of(&vec!["a", "b"]));
    println!("{} {}", nth(&vec![1.5, 2.5], 1), nth(&[1u8, 2], 0) + nth(&std::collections::VecDeque::from([3u8]), 0));
}
