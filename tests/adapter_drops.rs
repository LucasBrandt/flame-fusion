use std::collections::*;
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct D(i32);
impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
fn mk(n: i32) -> Vec<D> { (0..n).map(D).collect() }
fn early(v: Vec<D>) -> Result<i32, String> { let mut s = 0; for d in v { if d.0 == 2 { return Err(format!("at {}", d.0)) } s += d.0 } Ok(s) }
fn q(v: Vec<D>) -> Option<i32> { let x = v.into_iter().find(|d| d.0 == 1)?; print!("found "); Some(x.0) }
fn main() {
    macro_rules! t { ($n:expr, $($b:tt)*) => { { print!("{}: ", $n); { $($b)* } println!("|"); } } }
    t!("for break", for d in mk(4) { if d.0 == 1 { break } });
    t!("early", print!("{:?} ", early(mk(4))));
    t!("?", print!("{:?} ", q(mk(4))));
    t!("skip", let v: Vec<D> = mk(5).into_iter().skip(2).collect(); print!("{} ", v.len()));
    t!("take", let v: Vec<D> = mk(5).into_iter().take(2).collect(); print!("{} ", v.len()));
    t!("step", let v: Vec<D> = mk(5).into_iter().step_by(2).collect(); print!("{} ", v.len()));
    t!("filter", let v: Vec<D> = mk(5).into_iter().filter(|d| d.0 % 2 == 0).collect(); print!("{} ", v.len()));
    t!("nth", let mut i = mk(5).into_iter(); let x = i.nth(2); print!("got {x:?} "); drop(i); print!("i "));
    t!("rev", for d in mk(3).into_iter().rev() { print!("{} ", d.0) });
    t!("zip", for (a, b) in mk(3).into_iter().zip(mk(2)) { print!("{}{} ", a.0, b.0) });
    t!("chain", let mut c = mk(2).into_iter().chain(mk(1)); c.next(); print!("n "));
    t!("peek", let mut p = mk(3).into_iter().peekable(); p.peek(); print!("p "); p.next_if(|d| d.0 == 5); print!("q "));
    t!("max", print!("{:?} ", mk(4).into_iter().max()));
    t!("min_by_key", print!("{:?} ", mk(4).into_iter().min_by_key(|d| (d.0 - 2).abs())));
    t!("last", print!("{:?} ", mk(4).into_iter().last()));
    t!("fold", print!("{:?} ", mk(4).into_iter().fold(0, |a, d| a + d.0)));
    t!("reduce", print!("{:?} ", mk(4).into_iter().reduce(|a, b| if a.0 % 2 == 1 { a } else { b })));
    t!("partition", let (a, b): (Vec<D>, Vec<D>) = mk(4).into_iter().partition(|d| d.0 > 1); drop(b); print!("{} ", a.len()));
    t!("flat", for d in vec![mk(2), mk(3)].into_iter().flatten().skip(1) { if d.0 == 1 { print!("one "); break } });
    t!("map_while", let v: Vec<i32> = mk(4).into_iter().map_while(|d| (d.0 < 2).then_some(d.0)).collect(); print!("{v:?} "));
    t!("take_while", let v: Vec<D> = mk(4).into_iter().take_while(|d| d.0 < 2).collect(); print!("{v:?} "));
    t!("dedup", let mut v = mk(3); v.extend(mk(3)); v.sort(); v.dedup(); print!("{} ", v.len()));
    t!("drain", let mut v = mk(5); { let mut d = v.drain(1..4); d.next(); print!("n "); } print!("{v:?} "));
    t!("array", let [a, _, c] = [D(1), D(2), D(3)]; print!("{} {} ", a.0, c.0));
    t!("array map", let a = [D(1), D(2)].map(|d| d.0 * 2); print!("{a:?} "));
    t!("array iter", let mut i = [D(1), D(2), D(3)].into_iter(); i.next_back(); print!("nb "));
    t!("eq", print!("{} ", mk(3) == mk(3)));
    t!("swap", let mut v = mk(3); let x = std::mem::replace(&mut v[1], D(9)); print!("r "); v.swap(0, 2); drop(x));
    t!("btree range", let mut m: BTreeMap<i32, D> = (0..4).map(|i| (i, D(i))).collect(); let hi = m.split_off(&2); print!("s "); drop(m); print!("h "); drop(hi));
    t!("bt into", let m: BTreeMap<i32, D> = (0..4).map(|i| (i, D(i))).collect(); for (k, v) in m { if k == 1 { print!("b "); break } let _keep = v; });
    t!("heap", let mut h: BinaryHeap<D> = mk(4).into(); while let Some(d) = h.pop() { if d.0 == 2 { break } } print!("left "));
    t!("option", let mut o = Some(D(1)); o = None; print!("{o:?} "); o = Some(D(2)); if let Some(d) = o { print!("in {} ", d.0) } print!("after "));
    t!("tuple", let (a, _) = (D(1), D(2)); print!("t {} ", a.0));
    t!("nested", let v = vec![(D(1), vec![D(2), D(3)]), (D(4), vec![])]; for (a, mut b) in v { b.pop(); print!("[{}] ", a.0) });
    t!("unzip", let (a, b): (Vec<D>, Vec<i32>) = mk(3).into_iter().map(|d| { let n = d.0; (d, n) }).unzip(); print!("{} {} ", a.len(), b.len()));
    t!("collect res", let r: Result<Vec<D>, D> = mk(4).into_iter().map(|d| if d.0 == 2 { Err(d) } else { Ok(d) }).collect(); print!("{r:?} "));
    t!("sum", print!("{} ", mk(3).iter().map(|d| d.0).sum::<i32>()));
    t!("closure", let v = mk(2); let f = move || v.len(); print!("{} ", f()); let g = f; print!("{} ", g()));
    t!("box iter", let mut b: Box<dyn Iterator<Item = D>> = Box::new(mk(3).into_iter().filter(|d| d.0 != 0)); b.next(); print!("x "));
    t!("extend", let mut s: HashSet<D> = HashSet::new(); s.extend(vec![D(1), D(1)]); print!("{} ", s.len()));
    t!("windows", let v = mk(3); let w: Vec<D> = v.windows(2).map(|w| w[1].clone()).collect(); print!("{w:?} "));
    t!("group", let mut m: BTreeMap<bool, Vec<D>> = BTreeMap::new(); for d in mk(4) { m.entry(d.0 % 2 == 0).or_default().push(d) } print!("{m:?} "); m.remove(&true); print!("rm "));
    t!("temp", print!("{} ", mk(3).iter().filter(|d| d.0 > 0).count()));
    t!("match temp", match mk(2).first() { Some(d) => print!("f{} ", d.0), None => {} });
    t!("shadow", let x = D(1); let x = D(x.0 + 1); print!("s{} ", x.0));
}
