// The hasher of a map or a set in an impl for any: std's if the type names none, and the methods are there for either.
use std::collections::*; use std::hash::*; use std::marker::PhantomData;
trait N { fn n(&self) -> &'static str; } impl N for RandomState { fn n(&self) -> &'static str { "random" } } impl N for BuildHasherDefault<DefaultHasher> { fn n(&self) -> &'static str { "default" } } impl N for () { fn n(&self) -> &'static str { "unit" } }
trait W: Sized { fn w() -> String; fn m(&self) -> String { Self::w() } }
impl<K, S: N + Default> W for HashMap<K, i32, S> { fn w() -> String { S::default().n().to_string() } }
impl<K, S: N + Default> W for HashSet<K, S> { fn w() -> String { S::default().n().to_string() } }
fn free<K, V, S: N + Default>(_: &HashMap<K, V, S>) -> &'static str { S::default().n() }
fn own<K, S: N + Default>(_: HashSet<K, S>) -> &'static str { S::default().n() }
fn ph<K, S: N + Default>(_: PhantomData<HashSet<K, S>>) -> &'static str { S::default().n() }
fn many<K, V, S: N + Default>(m: &[HashMap<K, V, S>]) -> &'static str { let _ = m.len(); S::default().n() }
fn opt<K, V, S: N + Default>(m: Option<HashMap<K, V, S>>) -> &'static str { let _ = m.is_some(); S::default().n() }
struct Has<K, S> { of: HashMap<K, i32, S> } impl<K, S: N + Default> Has<K, S> { fn n(&self) -> &'static str { let _ = self.of.len(); S::default().n() } }
type D<K> = HashMap<K, i32, BuildHasherDefault<DefaultHasher>>;
fn main() {
 println!("{}", <HashMap<u8, i32>>::w()); println!("{}", HashSet::<u8>::w()); println!("{}", D::<u8>::w());
 let m: HashMap<u8, i32> = HashMap::new(); println!("{} {}", m.m(), free(&m)); let d: D<u8> = D::default(); println!("{} {}", d.m(), free(&d));
 let s: HashSet<u8> = HashSet::new(); println!("{} {}", s.m(), own(s)); println!("{}", ph(PhantomData::<HashSet<u8>>));
 println!("{} {}", many(&[m.clone()]), many(&[d.clone()])); println!("{} {}", opt(Some(m.clone())), opt(Some(d.clone())));
 println!("{} {}", opt::<u8, i32, RandomState>(None), Has { of: m.clone() }.n()); println!("{}", Has { of: d }.n());
 let v: Vec<HashMap<u8, i32>> = vec![m]; println!("{}", v[0].m()); println!("{}", v.iter().map(|x| free(x)).collect::<String>());
 let c: HashMap<u8, i32> = vec![(1u8, 2)].into_iter().collect(); println!("{} {}", c.m(), free(&c)); let c = HashMap::from([(1u8, 2)]); println!("{} {}", c.m(), free(&c));
 more();
}
struct Set(u8);
trait Fills { fn fill(&mut self, n: u8) -> &mut Self; fn twice(&mut self, n: u8) { self.fill(n); self.fill(n + 1); } fn new_one() -> Self where Self: Sized; }
impl<S: BuildHasher + Default> Fills for HashSet<u8, S> { fn fill(&mut self, n: u8) -> &mut Self { self.insert(n); self } fn new_one() -> Self { HashSet::default() } }
impl<S: BuildHasher + Default> Fills for HashMap<u8, i32, S> { fn fill(&mut self, n: u8) -> &mut Self { *self.entry(n).or_insert(0) += 1; self } fn new_one() -> Self { HashMap::with_capacity_and_hasher(3, S::default()) } }
trait Size { fn size_(&self) -> usize; fn keys_(&self) -> usize { self.size_() + 1 } }
impl<T, S> Size for HashSet<T, S> { fn size_(&self) -> usize { self.len() } } impl<K, V, S> Size for HashMap<K, V, S> { fn size_(&self) -> usize { self.len() } }
fn filled<T: Fills + Size>() -> usize { let mut t = T::new_one(); t.twice(3); t.twice(4); t.keys_() }
fn more() {
 type E = BuildHasherDefault<DefaultHasher>;
 println!("{} {} {} {}", filled::<HashSet<u8>>(), filled::<HashSet<u8, E>>(), filled::<HashMap<u8, i32>>(), filled::<D<u8>>());
 let all: Vec<Box<dyn Size>> = vec![Box::new(HashSet::<u8, E>::new_one()), Box::new(HashSet::from([1, 2])), Box::new(D::<u8>::new_one()), Box::new(HashMap::from([(1, 2)]))];
 println!("{:?} {}", all.iter().map(|x| x.keys_()).collect::<Vec<_>>(), Set(4).0);
 let mut s: HashSet<u8, E> = HashSet::default(); s.twice(1); let t = s.clone(); println!("{} {} {}", s == t, s.union(&t).count(), s.contains(&2));
}
