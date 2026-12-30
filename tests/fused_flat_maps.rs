// `fuse()` lets go of an iterator that is through, unless that may be trusted: a `flat_map` only as far as what it goes over.
struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0) } }
fn ds(n: i32) -> Vec<D> { (0..n).map(|i| D(i)).collect() }
struct Gaps(Vec<Option<i32>>);
impl Iterator for Gaps { type Item = i32; fn next(&mut self) -> Option<i32> { print!("g "); if self.0.is_empty() { None } else { self.0.remove(0) } } }
fn mk() -> impl Iterator<Item = (D, D)> { ds(2).into_iter().zip(Gaps(vec![Some(1), Some(2), None, Some(3)]).flat_map(|x| ds(x % 3))) }
fn main() {
  let mut it = mk().fuse(); it.next(); it.next(); it.next(); println!("|"); drop(it); println!();
  let mut it = mk().fuse(); while let Some(_) = it.next() {} println!("|"); drop(it); println!();
  let mut it = mk().fuse(); it.find(|_| false); println!("|"); drop(it); println!();
  let mut it = mk().fuse().skip_while(|_| true); it.next(); println!("|"); it.next(); println!("|"); drop(it); println!();
  let mut it = mk().skip_while(|_| true); it.next(); println!("|"); drop(it); println!();
  let mut it = mk().fuse(); it.nth(5); println!("|"); drop(it); println!();
  let mut it = ds(1).into_iter().zip(ds(3)).fuse(); it.next(); it.next(); println!("|"); drop(it); println!();
  let mut it = ds(1).into_iter().zip(ds(3)).fuse().skip_while(|_| true); it.next(); it.next(); println!("|"); drop(it); println!();
  let mut it = ds(1).into_iter().zip(ds(3)).fuse(); it.by_ref().zip(1..4).count(); println!("|"); drop(it); println!();
  let mut it = ds(1).into_iter().zip(ds(3).into_iter().map(|x| x)).fuse(); it.by_ref().find(|_| false); println!("|"); drop(it); println!();
  let mut it = ds(1).into_iter().chain(ds(3)).zip(ds(5).into_iter().filter(|_| true)).fuse(); it.by_ref().all(|_| true); println!("|"); drop(it); println!();
}
