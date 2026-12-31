// sort_by_cached_key sorts pairs of a key and a number, with partial_cmp.
use std::cmp::Ordering;
use std::cell::Cell;
thread_local!(static N: Cell<u32> = Cell::new(0));
macro_rules! k { ($n:ident, $t:ty, $v:expr) => {
#[derive(PartialEq, Eq, Clone, Copy, Debug)] struct $n($t);
impl PartialOrd for $n { fn partial_cmp(&self, o: &$n) -> Option<Ordering> { N.with(|n| n.set(n.get() + 1)); self.0.partial_cmp(&o.0) } }
impl Ord for $n { fn cmp(&self, o: &$n) -> Ordering { println!("cmp"); self.0.cmp(&o.0) } } } }
k!(K, u8, 0); k!(Q, u64, 0); k!(W, [u64; 4], 0);
fn main() {
    for n in [3u64, 15, 21, 40, 100, 500] {
        let mut x: Vec<u64> = (0..n).map(|i| i * 7919 % 257).collect();
        let mut y = x.clone(); let mut z = x.clone();
        x.sort_by_cached_key(|a| K((*a % 256) as u8)); println!("{} {} {:?}", n, N.replace(0), &x[..3]);
        y.sort_by_cached_key(|a| Q(*a % 50)); println!("{} {} {:?}", n, N.replace(0), &y[..3]);
        z.sort_by_cached_key(|a| W([*a % 20, 0, 1, 2])); println!("{} {} {:?}", n, N.replace(0), &z[..3]);
    }
}
