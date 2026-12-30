use std::collections::*;
#[derive(Debug,Clone,PartialEq,Eq)] struct L(i32);
impl PartialOrd for L { fn partial_cmp(&self, o:&L)->Option<std::cmp::Ordering>{ Some(self.cmp(o)) } }
impl Ord for L { fn cmp(&self, o:&L)->std::cmp::Ordering{ print!("{}?{} ", self.0, o.0); self.0.cmp(&o.0) } }
fn no(f: impl FnOnce()->usize) { println!("{:?}", std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok()); }
macro_rules! all { ($t:expr) => {
 let mut s: BTreeSet<_> = (0..3).map($t).collect(); s.retain(|_| false); no(|| s.range($t(5)..$t(1)).count()); s.clear(); no(|| s.range($t(5)..$t(1)).count());
 let mut a = BTreeSet::new(); a.append(&mut s); let mut b: BTreeSet<_> = (0..2).map($t).collect(); b.pop_first(); b.pop_first(); no(|| b.range($t(5)..$t(1)).count()); b.append(&mut a); no(|| b.range($t(5)..$t(1)).count());
 a.insert($t(1)); b.append(&mut a); no(|| a.range($t(5)..$t(1)).count()); no(|| b.range($t(5)..$t(1)).count());
 let c = b.split_off(&$t(9)); no(|| c.range($t(5)..$t(1)).count()); no(|| c.clone().range($t(5)..$t(1)).count()); let d = std::mem::take(&mut b); no(|| b.range($t(5)..$t(1)).count()); no(|| d.range($t(5)..$t(1)).count());
 let mut m: BTreeMap<_, i32> = [($t(1), 1)].into(); m.first_entry().unwrap().remove(); no(|| m.range($t(5)..$t(1)).count()); no(|| m.range_mut($t(5)..$t(1)).count()); no(|| m.extract_if($t(5)..$t(1), |_, _| true).count());  no(|| m.range(..).count()); let mut n = BTreeMap::new(); n = m; no(|| n.range($t(1)..$t(5)).count()); no(|| n.range($t(5)..$t(1)).count()); m = n.clone(); no(|| m.range($t(5)..$t(1)).count());
 let mut v = vec![n]; v[0].insert($t(1), 1); v[0].remove(&$t(1)); let w = v.pop().unwrap(); no(|| w.range($t(5)..$t(1)).count()); 
} }
fn main() { all!(|x: i32| x); 
 let mut s: BTreeSet<_> = (0..3).map(L).collect(); s.retain(|_| false); no(|| s.range(L(5)..L(1)).count()); s.clear(); no(|| s.range(L(5)..L(1)).count());
 let mut s: BTreeSet<_> = (0..3).map(L).collect(); while s.pop_first().is_some() {} no(|| s.range(L(5)..L(1)).count()); no(|| s.range(L(1)..L(5)).count()); no(|| s.clone().range(L(5)..L(1)).count()); }
