use std::fmt::Debug;
struct SW<'a>(&'a str); impl<'a, 'b> IntoIterator for &'a SW<'b> { type Item = char; type IntoIter = std::str::Chars<'b>; fn into_iter(self) -> Self::IntoIter { self.0.chars() } }
fn jaro<'a, 'b, I1, I2, E1, E2>(a: &'a I1, b: &'b I2) -> usize where &'a I1: IntoIterator<Item = E1>, &'b I2: IntoIterator<Item = E2>, E1: PartialEq<E2> { println!("{} {}", size_of::<E1>(), std::any::type_name::<E2>()); a.into_iter().zip(b.into_iter()).filter(|(x, y)| *x == *y).count() }
fn exact<B: Into<Vec<u8>>>(b: B) -> Vec<u8> { println!("{}", std::any::type_name::<B>()); b.into() }
fn child(x: impl Into<Option<u64>>) -> Option<u64> { x.into() }
struct Bucket<K, V> { key: K, v: V }
fn equal<'a, K: Eq, V>(key: &'a K, e: &'a [Bucket<K, V>]) -> impl Fn(&usize) -> bool + use<'a, K, V> { move |&i| K::eq(key, &e[i].key) }
fn mean<'a, T, I>(f: &str, alts: I) -> Option<String> where T: AsRef<str> + 'a, I: IntoIterator<Item = &'a T> { println!("{}", std::any::type_name::<T>()); alts.into_iter().find(|t| t.as_ref() == f).map(|t| t.as_ref().to_string()) }
fn with_alts<'a, T, I>(f: &str, alts: I) -> Option<String> where T: AsRef<str> + 'a, I: IntoIterator<Item = &'a T> { let alts: Vec<_> = alts.into_iter().collect(); mean(f, alts) }
fn show<T: Debug>(t: T) { println!("{t:?}"); }
fn main() {
    show(jaro(&SW("abc"), &SW("abd"))); show(jaro(&vec![1u8, 2], &[1u8, 3]));
    show(exact(vec![])); show(exact([1, 2])); show(exact(&[1, 2][..])); show(child(None)); show(child(4)); show(child(Some(3)));
    let l = [Bucket { key: vec![(1, "a")], v: 1 }, Bucket { key: vec![], v: 2 }]; let k = vec![(1, "a")]; let f = equal(&k, &l); show((f(&0), f(&1), l[0].v));
    show(with_alts("b", &["a", "b"])); show(with_alts("b", &["a".to_string()]));
}
