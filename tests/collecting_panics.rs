use std::collections::*; use std::panic::*; use std::cell::Cell;
thread_local!(static N: Cell<i32> = Cell::new(0));
fn tick(s: &str) { let m = N.with(|n| { n.set(n.get()-1); n.get() }); if m == 0 && !std::thread::panicking() { panic!("{s}") } }
#[derive(Debug)] struct K(i32, i32); impl Drop for K { fn drop(&mut self){ println!("drop {}.{}", self.0, self.1); tick("drop"); } }
impl PartialEq for K { fn eq(&self,o:&K)->bool { tick("eq"); self.0==o.0} } impl Eq for K{} impl PartialOrd for K { fn partial_cmp(&self,o:&K)->Option<std::cmp::Ordering>{Some(self.cmp(o))} } impl Ord for K { fn cmp(&self,o:&K)->std::cmp::Ordering{ tick("cmp"); self.0.cmp(&o.0) } }
fn t(name: &str, f: &dyn Fn()) { for n in 1..40 { N.with(|x| x.set(n)); println!("-- {name} {n}"); let ok = catch_unwind(AssertUnwindSafe(|| f())).is_ok(); if ok { break } } }
fn ks(l: &[i32]) -> Vec<K> { l.iter().enumerate().map(|(i, x)| K(*x, i as i32)).collect() }
fn main(){
  let l = [3, 1, 4, 1, 5];
  t("set", &|| { let s: BTreeSet<K> = ks(&l).into_iter().collect(); println!("{}", s.len()); });
  t("map", &|| { let s: BTreeMap<K, K> = ks(&l).into_iter().map(|k| { let v = K(k.0 + 100, k.1); (k, v) }).collect(); println!("{}", s.len()); });
  t("from", &|| { let s = BTreeSet::from([K(2, 0), K(1, 1), K(2, 2)]); println!("{}", s.len()); });
  t("heap", &|| { let s: BinaryHeap<K> = ks(&l).into(); println!("{}", s.len()); });
  t("heap from", &|| { let s = BinaryHeap::from(ks(&l)); println!("{}", s.into_sorted_vec().len()); });
  t("heap pop", &|| { let mut s: BinaryHeap<K> = ks(&l).into_iter().collect(); while let Some(x) = s.pop() { println!("{}", x.0); } });
  t("insert", &|| { let mut s = BTreeSet::new(); for k in ks(&l) { println!("{}", s.insert(k)); } s.remove(&K(4, 9)); println!("{}", s.len()); });
  t("map insert", &|| { let mut s = BTreeMap::new(); for k in ks(&l) { println!("{:?}", s.insert(k, K(7, 7)).is_some()); } });
  t("sort", &|| { let mut v = ks(&l); v.sort(); println!("{v:?}"); });

  t("retain", &|| { let mut v = ks(&[1, 1, 2, 2, 2, 3]); v.retain(|k| k.0 != 2); println!("{v:?}"); });
}
