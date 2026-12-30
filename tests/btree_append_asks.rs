use std::cell::{Cell, RefCell}; use std::collections::{BTreeMap, BTreeSet}; use std::cmp::Ordering; use std::panic::{catch_unwind, AssertUnwindSafe};
thread_local!(static LOG: RefCell<Vec<String>> = RefCell::new(vec![]); static FUSE: Cell<i32> = Cell::new(-1););
fn log(s: String) { LOG.with(|l| l.borrow_mut().push(s)); }
fn burn(w: &str) { FUSE.with(|f| { f.set(f.get() - 1); if f.get() == 0 { panic!("{w}") } }) }
#[derive(Debug)] struct K(u32, char);
impl PartialEq for K { fn eq(&self, o: &K) -> bool { self.0 == o.0 } } impl Eq for K {}
impl PartialOrd for K { fn partial_cmp(&self, o: &K) -> Option<Ordering> { Some(self.cmp(o)) } }
impl Ord for K { fn cmp(&self, o: &K) -> Ordering { log(format!("{}{}?{}{}", self.0, self.1, o.0, o.1)); burn("cmp"); self.0.cmp(&o.0) } }
impl Drop for K { fn drop(&mut self) { log(format!("-{}{}", self.0, self.1)); if !std::thread::panicking() { burn("drop"); } } }
#[derive(Debug)] struct V(u32, char); impl Drop for V { fn drop(&mut self) { log(format!("-v{}{}", self.0, self.1)); if !std::thread::panicking() { burn("dropv"); } } }
fn main() {
  std::panic::set_hook(Box::new(|_| {}));
  let mut seed = 7u32; let mut r = move |n: u32| { seed = seed.wrapping_mul(1103515245).wrapping_add(12345); (seed >> 16) % n };
  for round in 0..40 {
    let (n, m, top) = (r(40), r(30), 5 + r(60)); FUSE.set(-1);
    let mut a = BTreeMap::new(); let mut b = BTreeMap::new(); let mut sa = BTreeSet::new(); let mut sb = BTreeSet::new();
    for _ in 0..n { let k = r(top); a.insert(K(k, 'a'), V(k, 'a')); sa.insert(K(k, 'a')); } for _ in 0..m { let k = r(top); b.insert(K(k, 'b'), V(k, 'b')); sb.insert(K(k, 'b')); }
    LOG.take(); FUSE.set(if round % 3 == 0 { 1 + r(60) as i32 } else { -1 });
    let x = catch_unwind(AssertUnwindSafe(|| a.append(&mut b))).is_ok(); FUSE.set(-1); let l1 = LOG.take(); a.get(&K(3, 'q')); let l2 = LOG.take();
    println!("{x} {} {} {:?} {}", a.len(), b.len(), l1, l2.join(" "));
    println!("{:?}", a.iter().map(|(k, v)| format!("{}{}{}", k.0, k.1, v.1)).collect::<Vec<_>>());
    FUSE.set(if round % 4 == 0 { 1 + r(50) as i32 } else { -1 }); let y = catch_unwind(AssertUnwindSafe(|| sa.append(&mut sb))).is_ok(); FUSE.set(-1); println!("{y} {:?} {}", LOG.take(), sa.len());
    sa.insert(K(9, 'z')); println!("{:?}", LOG.take()); 
  }
}
