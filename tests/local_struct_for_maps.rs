// A local struct with the type parameters of an impl for maps, the hasher among them.
use std::collections::{BTreeMap, HashMap}; use std::hash::{BuildHasher, Hash}; use std::marker::PhantomData; use std::fmt; use std::fmt::Display;
trait De: Sized { fn de<D: Der>(d: D) -> Result<Self, String>; }
trait Vis: Sized { type Value; fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result;
  fn visit_map<A: Acc>(self, a: A) -> Result<Self::Value, String> { let _ = a; Err(format!("bad {}", &self as &dyn Expected)) }
  fn visit_str(self, a: &str) -> Result<Self::Value, String> { let _ = a; Err(format!("bad {}", &self as &dyn Expected)) } }
trait Expected { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result; }
impl<T> Expected for T where T: Vis { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { self.expecting(f) } }
impl<'a> Display for dyn Expected + 'a { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { Expected::fmt(self, f) } }
trait Acc { fn next<K: De, V: De>(&mut self) -> Result<Option<(K, V)>, String>; }
trait Der: Sized { fn map<V: Vis>(self, v: V) -> Result<V::Value, String>; fn text<V: Vis>(self, v: V) -> Result<V::Value, String>; }
impl De for String { fn de<D: Der>(d: D) -> Result<Self, String> { struct S; impl Vis for S { type Value = String; fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("a text") } fn visit_str(self, a: &str) -> Result<String, String> { Ok(a.to_string()) } } d.text(S) } }
macro_rules! map_impl { ($ty:ident < K $(: $kbound1:ident $(+ $kbound2:ident)*)*, V $(, $typaram:ident : $bound1:ident $(+ $bound2:ident)*)* >, $access:ident, $with:expr) => {
  impl<K, V $(, $typaram)*> De for $ty<K, V $(, $typaram)*> where K: De $(+ $kbound1 $(+ $kbound2)*)*, V: De, $($typaram: $bound1 $(+ $bound2)*),* {
    fn de<D: Der>(d: D) -> Result<Self, String> {
      struct MapVisitor<K, V $(, $typaram)*> { marker: PhantomData<$ty<K, V $(, $typaram)*>> }
      impl<K, V $(, $typaram)*> Vis for MapVisitor<K, V $(, $typaram)*> where K: De $(+ $kbound1 $(+ $kbound2)*)*, V: De, $($typaram: $bound1 $(+ $bound2)*),* {
        type Value = $ty<K, V $(, $typaram)*>;
        fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("a map") }
        fn visit_map<A>(self, mut $access: A) -> Result<Self::Value, String> where A: Acc { let mut values = $with; while let Some((k, v)) = $access.next()? { values.insert(k, v); } Ok(values) }
      }
      let visitor = MapVisitor { marker: PhantomData }; d.map(visitor)
    } } } }
map_impl!(BTreeMap<K: Ord, V>, map, BTreeMap::new());
map_impl!(HashMap<K: Eq + Hash, V, S: BuildHasher + Default>, map, HashMap::with_capacity_and_hasher(3, S::default()));
struct T(&'static str); impl Der for T { fn map<V: Vis>(self, v: V) -> Result<V::Value, String> { if self.0 == "" { v.visit_str("") } else { v.visit_map(L(self.0, 0)) } } fn text<V: Vis>(self, v: V) -> Result<V::Value, String> { v.visit_str(self.0) } }
struct L(&'static str, usize); impl Acc for L { fn next<K: De, V: De>(&mut self) -> Result<Option<(K, V)>, String> { self.1 += 1; if self.1 > 2 { Ok(None) } else { Ok(Some((K::de(T(self.0))?, V::de(T("v"))?))) } } }
fn main() {
  println!("{:?}", BTreeMap::<String, String>::de(T("a"))); println!("{:?}", HashMap::<String, String>::de(T("a"))); println!("{:?}", HashMap::<String, String>::de(T(""))); println!("{:?}", BTreeMap::<String, String>::de(T("")));
}
