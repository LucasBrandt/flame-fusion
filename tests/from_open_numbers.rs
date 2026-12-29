use std::collections::BTreeMap;
#[derive(Debug, Clone)] enum V { N(i64, &'static str), S(String), A(Vec<V>), O(BTreeMap<String, V>) }
macro_rules! from { ($($t:ty),*) => { $(impl From<$t> for V { fn from(n: $t) -> V { V::N(n as i64, stringify!($t)) } })* } } from!(i8, i16, i32, i64, u8, u16);
impl From<String> for V { fn from(s: String) -> V { V::S(s) } } impl From<&str> for V { fn from(s: &str) -> V { V::S(s.into()) } }
impl<T: Into<V>> From<Vec<T>> for V { fn from(v: Vec<T>) -> V { V::A(v.into_iter().map(Into::into).collect()) } }
impl<T: Into<V>> FromIterator<T> for V { fn from_iter<I: IntoIterator<Item = T>>(i: I) -> V { V::A(i.into_iter().map(Into::into).collect()) } }
impl<K: Into<String>, W: Into<V>> FromIterator<(K, W)> for V { fn from_iter<I: IntoIterator<Item = (K, W)>>(i: I) -> V { V::O(i.into_iter().map(|(k, v)| (k.into(), v.into())).collect()) } }
fn main() { later(); let c: V = [("x", 1), ("y", 2)].into_iter().map(|(k, v)| (k.to_string(), v)).collect(); println!("{c:?}"); println!("{:?} {:?}", V::from_iter(["p", "q"]), V::from(vec![1u8, 2])); println!("{:?} {:?}", V::from(3), V::from(vec![4, 5])); let d: V = [6, 7].into_iter().collect(); println!("{d:?}"); let e: V = vec![("k", "v")].into_iter().collect(); println!("{e:?}"); }
fn small(x: u8) -> u8 { x }
#[test] fn t() {}
pub fn later() { let x = 3; let v = V::from(x); println!("{v:?} {}", small(x)); let y = 9; let w: V = y.into(); println!("{w:?} {}", small(y)); let z = if x > 2 { 5 } else { 6 }; println!("{:?}", V::from(z)); println!("{:?}", V::from(-7)); }
