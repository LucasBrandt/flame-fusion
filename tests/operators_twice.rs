use std::ops::*; use std::fmt::Debug;
trait A: PartialEq<Foo> + PartialEq<Bar> {} struct Foo; struct Bar; struct Im;
impl PartialEq<Foo> for Im { fn eq(&self, _: &Foo) -> bool { true } } impl PartialEq<Bar> for Im { fn eq(&self, _: &Bar) -> bool { false } } impl A for Im {}
fn f<T: PartialEq<Foo> + PartialEq<Bar>>(t: &T) { println!("{} {} {}", *t == Foo, *t == Bar, *t != Bar); println!("{}", t.eq(&Bar)); }
#[derive(Clone, Copy, Debug)] struct V(i32); impl Add<i32> for V { type Output = V; fn add(self, o: i32) -> V { V(self.0 + o) } } impl Add<V> for V { type Output = V; fn add(self, o: V) -> V { V(self.0 * o.0) } }
fn g<T: Add<i32, Output = T> + Add<T, Output = T> + Copy + Debug>(t: T) { println!("{:?} {:?} {:?}", t + 1, t + t, t.add(5)); }
trait Conv: From<u8> + From<bool> + Debug {} #[derive(Debug)] struct C(String); impl From<u8> for C { fn from(x: u8) -> C { C(format!("u{x}")) } } impl From<bool> for C { fn from(x: bool) -> C { C(format!("b{x}")) } } impl Conv for C {}
fn h<T: Conv>() { println!("{:?} {:?}", T::from(1u8), T::from(true)); let x: T = 3u8.into(); println!("{x:?}"); }
trait Get<K> { type Out: Debug; fn get(&self, k: K) -> Self::Out; } struct M; impl Get<usize> for M { type Out = i32; fn get(&self, k: usize) -> i32 { k as i32 } } impl Get<&str> for M { type Out = String; fn get(&self, k: &str) -> String { k.to_uppercase() } }
fn k<'a, T: Get<usize, Out = i32> + Get<&'a str, Out = String>>(t: &T) { println!("{:?} {:?}", t.get(3), t.get("ab")); }
fn d(x: &dyn A) { println!("{}", *x == Foo); println!("{}", *x == Bar); println!("{}", *x != Bar); }
fn e(x: &dyn Get<usize, Out = i32>, y: Box<dyn Get<&str, Out = String>>) { println!("{:?} {:?}", x.get(4), y.get("q")); }
fn main() { f(&Im); g(V(3)); h::<C>(); k(&M); e(&M, Box::new(M)); d(&Im); }
#[allow(dead_code)] fn g2<T: Add<i32, Output = T> + Add<T, Output = T> + Copy + Debug + PartialEq<Foo> + PartialEq<Bar>>(t: T) { println!("{:?} {:?} {}", T::add(t, 5), Add::add(t, t), T::eq(&t, &Bar)); }
