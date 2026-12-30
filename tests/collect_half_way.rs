use std::collections::*;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
struct D(u32);
impl Drop for D { fn drop(&mut self) { print!("d{} ", self.0); } }
#[derive(Debug)]
struct Big(u32, [u64; 4]);
impl Drop for Big { fn drop(&mut self) { print!("B{} ", self.0); } }
struct Small(u8);
impl Drop for Small { fn drop(&mut self) { print!("s{} ", self.0); } }
struct Sum(u32);
impl Drop for Sum { fn drop(&mut self) { print!("S{} ", self.0); } }
impl std::iter::Sum<D> for Sum { fn sum<I: Iterator<Item = D>>(it: I) -> Sum { let mut t = Sum(0); for x in it { t.0 += x.0; } t } }
impl std::iter::FromIterator<D> for Sum { fn from_iter<I: IntoIterator<Item = D>>(it: I) -> Sum { it.into_iter().map(|x| x).sum() } }
fn v(n: u32) -> Vec<D> { (0..n).map(D).collect() }
fn boom(x: D, at: u32) -> D { if x.0 == at { panic!("boom") } D(x.0 + 100) }
fn t(name: &str, f: impl FnOnce()) {
    print!("{name}: ");
    let r = catch_unwind(AssertUnwindSafe(f));
    println!("{}", if r.is_err() { "caught" } else { "fine" });
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    t("vec same", || { let _: Vec<D> = v(5).into_iter().map(|x| boom(x, 2)).collect(); });
    t("vec big", || { let _: Vec<Big> = v(5).into_iter().map(|x| { let y = boom(x, 2); Big(y.0, [0; 4]) }).collect(); });
    t("vec small", || { let _: Vec<Small> = v(5).into_iter().map(|x| { let y = boom(x, 2); Small(y.0 as u8) }).collect(); });
    t("vec rc", || { let _: Vec<Rc<D>> = v(5).into_iter().map(|x| Rc::new(boom(x, 2))).collect(); });
    t("vec pair", || { let _: Vec<(D, D)> = v(5).into_iter().map(|x| (boom(x, 2), D(7))).collect(); });
    t("vec filter", || { let _: Vec<D> = v(5).into_iter().filter(|x| if x.0 == 3 { panic!() } else { x.0 != 1 }).collect(); });
    t("vec enumerate", || { let _: Vec<(usize, D)> = v(5).into_iter().enumerate().map(|(i, x)| (i, boom(x, 2))).collect(); });
    t("vec zip", || { let _: Vec<(D, D)> = v(5).into_iter().zip(v(4)).map(|(x, y)| (boom(x, 2), y)).collect(); });
    t("vec chain", || { let _: Vec<D> = v(3).into_iter().chain(v(4)).map(|x| boom(x, 2)).collect(); });
    t("vec rev", || { let _: Vec<D> = v(5).into_iter().rev().map(|x| boom(x, 2)).collect(); });
    t("vec take", || { let _: Vec<D> = v(5).into_iter().map(|x| boom(x, 2)).take(4).collect(); });
    t("vec skip", || { let _: Vec<D> = v(5).into_iter().skip(1).map(|x| boom(x, 2)).collect(); });
    t("vec option", || { let _: Option<Vec<D>> = v(5).into_iter().map(|x| Some(boom(x, 2))).collect(); });
    t("vec result", || { let _: Result<Vec<D>, D> = v(5).into_iter().map(|x| Ok(boom(x, 2))).collect(); });
    t("vec resulterr", || { let _: Result<Vec<D>, D> = v(5).into_iter().map(|x| if x.0 == 2 { Err(x) } else { Ok(boom(x, 3)) }).collect(); });
    t("deque", || { let _: VecDeque<D> = v(5).into_iter().map(|x| boom(x, 2)).collect(); });
    t("deque big", || { let _: VecDeque<Big> = v(5).into_iter().map(|x| { let y = boom(x, 2); Big(y.0, [0; 4]) }).collect(); });
    t("from deque", || { let _: Vec<D> = v(5).into_iter().collect::<VecDeque<D>>().into_iter().map(|x| boom(x, 2)).collect(); });
    t("list", || { let _: LinkedList<D> = v(5).into_iter().map(|x| boom(x, 2)).collect(); });
    t("btree", || { let _: BTreeMap<u32, D> = v(5).into_iter().map(|x| (9 - x.0, boom(x, 2))).collect(); });
    t("btreeset", || { let _: BTreeSet<D> = v(5).into_iter().map(|x| boom(x, 2)).collect(); });
    t("heap", || { let _: BinaryHeap<D> = v(5).into_iter().map(|x| boom(x, 2)).collect(); });
    t("hash", || { let _: HashMap<u32, D> = v(5).into_iter().map(|x| (1, boom(x, 2))).collect(); });
    t("hashset", || { let _: HashSet<D> = v(5).into_iter().map(|x| boom(x, 1)).collect(); });
    t("box", || { let _: Box<[D]> = v(5).into_iter().map(|x| boom(x, 2)).collect(); });
    t("rc", || { let _: Rc<[D]> = v(5).into_iter().map(|x| boom(x, 2)).collect(); });
    t("rc filter", || { let _: Rc<[D]> = v(5).into_iter().filter(|_| true).map(|x| boom(x, 2)).collect(); });
    t("rc array", || { let _: Rc<[D]> = [D(0), D(1), D(2), D(3)].into_iter().map(|x| boom(x, 2)).collect(); });
    t("range", || { let _: Vec<D> = (0..5).map(|x| boom(D(x), 2)).collect(); });
    t("array", || { let _: Vec<D> = [D(0), D(1), D(2), D(3)].into_iter().map(|x| boom(x, 2)).collect(); });
    t("array map", || { let _ = [D(0), D(1), D(2), D(3)].map(|x| boom(x, 2)); });
    t("from_fn", || { let _: [D; 4] = std::array::from_fn(|x| boom(D(x as u32), 2)); });
    t("unzip", || { let _: (Vec<D>, Vec<D>) = v(5).into_iter().map(|x| (D(50 + x.0), boom(x, 2))).unzip(); });
    t("partition", || { let _: (Vec<D>, Vec<D>) = v(5).into_iter().partition(|x| if x.0 == 3 { panic!() } else { x.0 % 2 == 0 }); });
    t("sum", || { let _: Sum = v(5).into_iter().map(|x| boom(x, 2)).sum(); });
    t("own from_iter", || { let _: Sum = v(5).into_iter().map(|x| boom(x, 2)).collect(); });
    t("fold", || { let _ = v(5).into_iter().fold(D(70), |a, x| { boom(x, 2); D(a.0 + 1) }); });
    t("fold vec", || { let _ = v(5).into_iter().fold(vec![D(70)], |mut a, x| { a.push(boom(x, 2)); a }); });
    t("reduce", || { let _ = v(5).into_iter().reduce(|a, x| boom(x, 2)); });
    t("unit", || { let _: () = v(5).into_iter().map(|x| { boom(x, 2); }).collect(); });
    t("max_by", || { let _ = v(5).into_iter().max_by(|a, b| if b.0 == 3 { panic!() } else { a.0.cmp(&b.0) }); });
    t("max_by_key", || { let _ = v(5).into_iter().max_by_key(|a| if a.0 == 3 { panic!() } else { D(a.0 + 30) }); });
    t("last", || { let _ = v(5).into_iter().map(|x| boom(x, 2)).last(); });
    t("count", || { let _ = v(5).into_iter().map(|x| boom(x, 2)).count(); });
    t("flat_map", || { let _: Vec<D> = v(4).into_iter().flat_map(|x| vec![D(20 + x.0), boom(x, 2)]).collect(); });
    t("flatten", || { let _: Vec<D> = vec![v(2), v(3)].into_iter().flatten().map(|x| boom(x, 2)).collect(); });
    t("peekable", || { let _: Vec<D> = v(5).into_iter().map(|x| boom(x, 2)).peekable().collect(); });
    t("map_while", || { let _: Vec<D> = v(5).into_iter().map_while(|x| Some(boom(x, 2))).collect(); });
    t("scan", || { let _: Vec<D> = v(5).into_iter().scan(D(60), |s, x| { s.0 += 1; Some(boom(x, 2)) }).collect(); });
    t("drain", || { let mut a = v(5); let _: Vec<D> = a.drain(1..4).map(|x| boom(x, 2)).collect(); });
}
