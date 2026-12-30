// `K: Borrow<Q>` where Q is K again: the key itself, and not what its `impl Borrow<str>` lends.
use std::borrow::{Borrow, BorrowMut};
use std::collections::HashMap;
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Name(String);
impl Borrow<str> for Name { fn borrow(&self) -> &str { &self.0 } }
impl BorrowMut<str> for Name { fn borrow_mut(&mut self) -> &mut str { &mut self.0 } }
trait Same<K: ?Sized> { fn same(&self, key: &K) -> bool; }
impl<Q: ?Sized, K: ?Sized> Same<K> for Q where Q: Eq, K: Borrow<Q> {
    fn same(&self, key: &K) -> bool { *self == *key.borrow() }
}
fn find<'a, K, Q: ?Sized + Same<K>>(key: &'a Q, all: &'a [K]) -> impl Fn(&usize) -> bool + 'a { move |&i| Q::same(key, &all[i]) }
fn at<K: Eq>(all: &[K], key: K) -> Option<usize> { let eq = find(&key, all); (0..all.len()).find(eq) }
fn get<K: Eq + Borrow<Q>, Q: ?Sized + Eq>(all: &[K], key: &Q) -> Option<usize> { all.iter().position(|k| k.borrow() == key) }
fn show<T: std::fmt::Debug, B: Borrow<T>>(b: B) -> String { let t: &T = b.borrow(); format!("{:?}", t) }
fn grow<B: BorrowMut<Name>>(mut b: B) -> String { b.borrow_mut().0.push('!'); format!("{:?}", b.borrow()) }
fn size<B: ?Sized + Borrow<str>>(b: &B) -> usize { b.borrow().len() }
fn main() {
    let all = vec![Name("a".into()), Name("b".into())];
    println!("{:?} {:?}", at(&all, Name("b".into())), at(&all, Name("c".into())));
    println!("{:?} {:?} {:?}", get(&all, "b"), get(&all, &Name("b".into())), get::<_, str>(&all, "c"));
    println!("{} {}", "b".same(&all[1]), all[1].same(&all[1]));
    println!("{} {}", show::<Name, _>(Name("x".into())), show::<Name, _>(&Name("y".into())));
    println!("{} {}", grow(Name("x".into())), grow(&mut Name("z".into())));
    println!("{} {}", size(&all[0]), size("abc"));
    let mut m: HashMap<Name, i32> = HashMap::new();
    *m.entry(Name("k".into())).or_insert(0) += 1;
    *m.entry(Name("k".into())).or_insert(0) += 1;
    println!("{:?} {:?} {:?}", m.get("k"), m.get(&Name("k".into())), m.len());
}
