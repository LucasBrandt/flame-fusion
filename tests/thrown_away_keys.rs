use std::cmp::*;
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)] struct D(i32); impl Drop for D { fn drop(&mut self) { print!(" d{}", self.0) } }
#[derive(Debug, Clone)] struct T(i32, i32); impl Drop for T { fn drop(&mut self) { print!(" t{}.{}", self.0, self.1) } } impl PartialEq for T { fn eq(&self, o: &T) -> bool { self.0 == o.0 } } impl Eq for T {} impl PartialOrd for T { fn partial_cmp(&self, o: &T) -> Option<Ordering> { self.0.partial_cmp(&o.0) } } impl Ord for T { fn cmp(&self, o: &T) -> Ordering { self.0.cmp(&o.0) } }
fn v(s: i32, n: i32) -> Vec<T> { (1..=n).map(|i| T(i, s)).collect() }
macro_rules! t { ($n:literal, $e:expr) => {{ print!("{}:", $n); let r = $e; print!(" |"); drop(r); println!(); }} }
fn gen<K: Ord>(v: Vec<K>, w: Vec<K>) -> bool { v.into_iter().partial_cmp(w).is_some() }
fn main() {
 t!("eq", v(1, 3).into_iter().eq(v(2, 3))); t!("eq2", v(1, 2).into_iter().eq(v(2, 3))); t!("eq3", v(1, 3).into_iter().eq(v(2, 2))); t!("cmp", v(1, 3).into_iter().cmp(v(2, 2))); t!("cmpby", v(1, 3).into_iter().lt(vec![T(1, 9), T(5, 9), T(6, 9)])); t!("gen", gen(v(1, 2), v(2, 2)));
 t!("sorted", vec![T(1, 1), T(3, 1), T(2, 1), T(9, 1)].into_iter().is_sorted()); t!("sortedby", vec![T(1, 1), T(3, 1), T(2, 1), T(9, 1)].into_iter().is_sorted_by(|a, b| a < b)); t!("sortedkey", vec![T(1, 1), T(3, 1), T(2, 1), T(9, 1)].into_iter().is_sorted_by_key(|a| D(a.0)));
 t!("maxk", v(1, 3).into_iter().max_by_key(|t| D(t.0 % 2))); t!("mink", v(1, 3).into_iter().min_by_key(|t| D(t.0 % 2))); t!("maxk1", v(1, 1).into_iter().max_by_key(|t| D(t.0 % 2))); t!("tiemax", max(T(1, 1), T(1, 2))); t!("tiemin", min(T(1, 1), T(1, 2)));
 t!("maxby", max_by(T(1, 1), T(2, 1), |a, b| a.0.cmp(&b.0))); t!("maxbyk", max_by_key(T(1, 1), T(2, 1), |a| a.0)); t!("minbyk", min_by_key(T(1, 1), T(2, 1), |a| D(a.0))); t!("maxbyk2", max_by_key(T(1, 1), T(1, 2), |a| D(a.0)));
 t!("c1", T(1, 1).clamp(T(2, 1), T(3, 1))); t!("c2", T(9, 1).clamp(T(2, 1), T(3, 1))); t!("c3", T(2, 1).clamp(T(1, 1), T(3, 1)));
 t!("ref", { let a = T(1, 1); let b = T(2, 1); max(&a, &b).0 + a.1 }); t!("opt", max(Some(T(1, 1)), Some(T(2, 1)))); t!("vecs", max(v(1, 2), v(2, 3))); t!("tup", min((1, T(2, 2)), (1, T(1, 1)))); t!("mix", { let d = D(5); let r = max((&d, 1), (&d, 2)).1; r });
 t!("scan", v(1, 2).into_iter().scan(Some(D(4)), |s, t| s.take().map(|d| d.0 + t.0)).collect::<Vec<_>>()); t!("scan2", (0..2).scan(D(4), |s, t| { *s = D(s.0 + t); Some(t) }).last());
 t!("dedup", { let mut a = v(1, 4); a.dedup_by_key(|t| D(t.0 / 2)); a }); t!("bs", { let a = v(1, 4); a.binary_search_by_key(&&D(3), |t| Box::leak(Box::new(D(t.0)))).is_ok() }); t!("cached", { let mut a = vec![T(3, 1), T(1, 1), T(2, 1)]; a.sort_by_cached_key(|t| D(t.0)); a });
 t!("cell", { let c = std::cell::Cell::new(Some(D(1))); c.set(None); c.set(Some(D(2))); c.take() }); t!("fold", v(1, 3).into_iter().fold(T(0, 0), max)); t!("red", v(1, 3).into_iter().reduce(T::min)); t!("vecmax", vec![v(1, 1), v(2, 2)].into_iter().max()); t!("optor", Some(D(1)).map_or_else(|| D(2), |d| D(d.0 + 5)));
}
