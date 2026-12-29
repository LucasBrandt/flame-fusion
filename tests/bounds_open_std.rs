use std::borrow::{Borrow, Cow};
use std::collections::*;
use std::convert::TryFrom;
use std::fmt::{Debug, Display};
use std::ops::Deref;
fn bytes_of<T: AsRef<[U]>, U: Debug + Clone>(x: T) -> Vec<U> { x.as_ref().to_vec() }
fn len_of<U>(x: impl AsRef<[U]>) -> usize { x.as_ref().len() }
fn all<T: Debug, I: Into<T>>(it: impl IntoIterator<Item = I>) -> Vec<T> { it.into_iter().map(Into::into).collect() }
fn strings(it: impl IntoIterator<Item = impl Into<String>>) -> Vec<String> { it.into_iter().map(|s| s.into()).collect() }
fn maybe<T: Debug>(x: Option<impl Into<T>>) -> Option<T> { x.map(Into::into) }
fn narrow<T: TryFrom<i64>>(x: i64) -> Option<T> { T::try_from(x).ok() }
fn try_all<T, U: TryInto<T>>(v: Vec<U>) -> Result<Vec<T>, U::Error> { v.into_iter().map(|x| x.try_into()).collect() }
fn find<K: Borrow<Q> + Ord, Q: Ord + ?Sized, V: Copy>(m: &BTreeMap<K, V>, q: &Q) -> Option<V> { m.get(q).copied() }
fn has<T: Borrow<str>>(v: &[T], s: &str) -> bool { v.iter().any(|x| x.borrow() == s) }
fn items<C>(c: C) -> Vec<C::Item> where C: IntoIterator, C::Item: Ord { let mut v: Vec<_> = c.into_iter().collect(); v.sort(); v }
fn sum_deref<P: Deref<Target = [T]>, T: Copy + std::iter::Sum>(p: P) -> T { p.iter().copied().sum() }
fn owned<'a, B: ToOwned + ?Sized>(c: impl Into<Cow<'a, B>>) -> B::Owned where B: 'a { c.into().into_owned() }
fn pairs<K, V, I>(it: I) -> HashMap<K, Vec<V>> where I: IntoIterator<Item = (K, V)>, K: std::hash::Hash + Eq { let mut m: HashMap<K, Vec<V>> = HashMap::new(); for (k, v) in it { m.entry(k).or_default().push(v); } m }
fn show_err<T: std::str::FromStr>(s: &str) -> String where T::Err: Display, T: Debug { match s.parse::<T>() { Ok(x) => format!("{x:?}"), Err(e) => format!("{e}") } }
fn apply<F, A, B>(f: F, a: A) -> B where F: Fn(A) -> B { f(a) }
fn boxed<T: 'static + Debug>(x: impl Into<Box<T>>) -> Box<dyn Debug> { x.into() }
struct Builder<T> { parts: Vec<T>, name: Cow<'static, str>, on: Option<Box<dyn Fn(&T) -> bool>> }
impl<T: Debug + 'static> Builder<T> {
    fn new(name: impl Into<Cow<'static, str>>) -> Self { Builder { parts: vec![], name: name.into(), on: None } }
    fn part(mut self, p: impl Into<T>) -> Self { self.parts.push(p.into()); self }
    fn parts<I>(mut self, p: I) -> Self where I: IntoIterator, I::Item: Into<T> { self.parts.extend(p.into_iter().map(Into::into)); self }
    fn on(mut self, f: impl Fn(&T) -> bool + 'static) -> Self { self.on = Some(Box::new(f)); self }
    fn build(self) -> String { let f = self.on.unwrap_or_else(|| Box::new(|_| true)); format!("{}: {:?}", self.name, self.parts.iter().filter(|p| f(p)).collect::<Vec<_>>()) }
}
fn main() {
    println!("{:?} {:?} {:?}", bytes_of("ab"), bytes_of(vec!['a']), bytes_of([1u16, 2]));
    println!("{:?} {:?}", len_of::<u8>("abc"), len_of(vec![1, 2]));
    println!("{:?} {:?}", all::<f64, _>([1i32, 2]), all::<String, _>(["a", "b"]));
    println!("{:?} {:?} {:?}", strings(["a"]), strings(vec!['c', 'd']), strings([String::from("x")].iter()));
    println!("{:?} {:?}", maybe::<i64>(Some(4u8)), maybe::<String>(None::<&str>));
    println!("{:?} {:?} {:?}", narrow::<u8>(300), narrow::<u8>(200), narrow::<i16>(-5));
    let r: Result<Vec<u8>, _> = try_all(vec![1i32, 2]); println!("{r:?}"); let r: Result<Vec<u8>, _> = try_all(vec![1i32, -2]); println!("{r:?}");
    let m = BTreeMap::from([(String::from("k"), 5)]); println!("{:?} {:?}", find(&m, "k"), find(&m, &String::from("z")));
    let m = BTreeMap::from([(vec![1, 2], 'v')]); println!("{:?}", find(&m, &[1, 2][..]));
    println!("{} {}", has(&["a", "b"], "b"), has(&[String::from("q")], "b"));
    println!("{:?} {:?}", items([3, 1, 2]), items(HashSet::from(["b", "a"])));
    println!("{} {}", sum_deref(vec![1.5, 2.0]), sum_deref(Box::<[i32]>::from([1, 2])));
    println!("{:?} {:?} {:?}", owned::<str>("a"), owned::<str>(String::from("b")), owned::<[i32]>(vec![1]));
    let m = pairs([("a", 1), ("b", 2), ("a", 3)]); println!("{:?} {:?}", m["a"], m.get("b"));
    println!("{} {} {}", show_err::<i8>("300"), show_err::<bool>("yes"), show_err::<char>("ab"));
    println!("{:?} {:?}", apply(|x: u8| x.checked_add(1), 255), apply(str::len, "four"));
    println!("{:?}", boxed::<i32>(5));
    println!("{}", Builder::<String>::new("b").part("x").part('y').parts(["z", "w"]).on(|s| s != "z").build());
    println!("{}", Builder::<i64>::new(format!("n{}", 1)).part(1i32).part(2u8).parts(vec![7u32]).build());
    println!("{}", Builder::<Option<u8>>::new("o").part(1).part(None).parts([Some(3)]).build());
    println!("{}", Builder::<Vec<char>>::new("v").part(['a']).part(vec!['b', 'c']).build());
}
