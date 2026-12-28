#[derive(Debug, Clone)] struct D(u8); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
struct S { m: Vec<(D, bool)>, f: Vec<bool> }
impl S { fn ids(&self) -> Vec<D> { self.f.iter().enumerate().map(|(i, _)| D(i as u8)).collect() }
 fn on(&self) -> Vec<D> { self.ids().into_iter().zip(self.f.iter().map(|b| *b)).filter(|(_, ig)| *ig).map(|(d, _)| d).collect() } }
fn main() { more(); let s = S { m: vec![(D(9), true)], f: vec![true, false, true] }; let v = s.on(); println!("{:?}", v); 
 let w: Vec<(D, bool)> = vec![(D(5), true), (D(6), false)].into_iter().filter(|(_, k)| *k).collect(); println!("{:?}", w); println!("{}", s.m.iter().filter(|(_, k)| *k).count());
 let p = w.iter().position(|(_, k)| *k); println!("{:?}", p); let mut u = vec![(D(7), 1), (D(8), 2)]; u.retain(|(_, n)| *n > 1); println!("{:?}", u); let x = vec![(D(3), 0)].into_iter().find(|(_, n)| *n == 0); println!("{:?}", x); }
struct P { d: D, n: u8 } struct Q(D, u8); type N = ((D, u8), u8);
fn see(&(_, n): &(D, u8)) -> u8 { n } fn mu((_, n): &mut (D, u8)) { *n += 1; } fn own((_, n): (D, u8)) -> u8 { println!("in own"); n }
fn more() { let v = vec![(D(20), 1u8), (D(21), 2)]; println!("{}", v.iter().filter(|&(_, n)| *n > 1).count()); println!("{}", v.iter().map(|(_, n)| n).sum::<u8>()); println!("{}", see(&v[0]));
 let mut v = v; mu(&mut v[1]); v.iter_mut().for_each(|(_, n)| *n *= 2); println!("{:?}", v); println!("{}", own((D(22), 4))); println!("--");
 let ps = vec![P { d: D(30), n: 1 }, P { d: D(31), n: 0 }]; let ps: Vec<P> = ps.into_iter().filter(|P { n, d: _ }| *n > 0).collect(); println!("{}", ps.len()); println!("{}", ps.iter().any(|P { d, .. }| d.0 == 30));
 let qs: Vec<Q> = vec![Q(D(40), 1), Q(D(41), 0)].into_iter().filter(|Q(_, n)| *n > 0).collect(); println!("{} {}", qs.len(), qs[0].0 .0);
 let ns: Vec<N> = vec![((D(50), 1), 1), ((D(51), 1), 0)]; println!("{}", ns.iter().filter(|((_, a), b)| a == b).count()); let ns: Vec<N> = ns.into_iter().filter(|((_, a), b)| a == b).collect(); println!("{}", ns.len());
 ns.into_iter().for_each(|((_, a), b)| println!("{} {}", a, b)); let o: Option<(D, u8)> = Some((D(60), 1)); println!("{}", o.as_ref().map_or(0, |(_, n)| *n)); println!("{:?}", o.filter(|(_, n)| *n > 3)); println!("end"); }
