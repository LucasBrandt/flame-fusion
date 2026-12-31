// exit: 101
// Ruby takes an object to be equal to itself, and a list to be as great as itself, without a look at what is in it.
#![allow(warnings)]
use std::cmp::Ordering;
use std::collections::*;
use std::rc::Rc;
use std::cell::Cell;
thread_local! { static N: Cell<u32> = Cell::new(0); }
fn n(what: &str) { println!("{what}: {}", N.with(|n| n.replace(0))); }
fn hit() { N.with(|n| n.set(n.get() + 1)); }
#[derive(Debug, Clone)]
struct A(i32);
impl PartialEq for A { fn eq(&self, o: &A) -> bool { hit(); self.0 == o.0 } }
impl Eq for A {}
impl PartialOrd for A { fn partial_cmp(&self, o: &A) -> Option<Ordering> { Some(self.cmp(o)) } }
impl Ord for A { fn cmp(&self, o: &A) -> Ordering { hit(); self.0.cmp(&o.0) } }
#[derive(Debug, Clone, Copy)]
struct Never(i32);
impl PartialEq for Never { fn eq(&self, _: &Never) -> bool { false } }
impl PartialOrd for Never { fn partial_cmp(&self, _: &Never) -> Option<Ordering> { None } }
#[derive(Debug, Clone, PartialEq, PartialOrd)]
struct Holds { a: Never, b: Vec<Never>, f: f64 }
#[derive(Debug, Clone, PartialEq, PartialOrd)]
enum E { X(Never), Y(Vec<f64>), Z }
fn heard() {
    let v = vec![A(1), A(2)];
    println!("{:?}", v.cmp(&v)); n("cmp");
    println!("{:?}", v.partial_cmp(&v)); n("pcmp");
    println!("{:?}", v == v); n("eq");
    println!("{:?}", v != v); n("ne");
    println!("{:?}", v < v); n("lt");
    println!("{:?}", v[..].cmp(&v[..])); n("slice cmp");
    println!("{:?}", v[..] == v[..]); n("slice eq");
    println!("{:?}", (&v, 1) == (&v, 1)); n("tuple eq");
    println!("{:?}", (&v, 1).cmp(&(&v, 1))); n("tuple cmp");
    println!("{:?}", Some(&v) == Some(&v)); n("opt eq");
    println!("{:?}", Some(&v).cmp(&Some(&v))); n("opt cmp");
    println!("{:?}", v.contains(&v[1])); n("contains");
    println!("{:?}", (&v).max(&v)); n("max");
    let r = [&v, &v, &v];
    let mut s = r; s.sort(); n("sort");
    println!("{}", r.iter().max().unwrap().len()); n("iter max");
    println!("{}", r.is_sorted()); n("is_sorted");
    let mut d = r.to_vec(); d.dedup(); println!("{}", d.len()); n("dedup");
    let rc = Rc::new(A(1));
    println!("{:?} {:?}", rc == rc.clone(), rc.cmp(&rc)); n("rc");
    let q: VecDeque<_> = v.iter().cloned().collect();
    println!("{:?} {:?}", q == q, q.cmp(&q)); n("deque");
    let l: LinkedList<_> = v.iter().cloned().collect();
    println!("{:?} {:?}", l == l, l.cmp(&l)); n("list");
    let b: BTreeSet<_> = v.iter().cloned().collect(); n("bset make");
    println!("{:?} {:?}", b == b, b.cmp(&b)); n("bset");
    let m: BTreeMap<i32, A> = v.iter().cloned().map(|a| (a.0, a)).collect();
    println!("{:?} {:?}", m == m, m.cmp(&m)); n("bmap");
    let h: HashMap<i32, A> = v.iter().cloned().map(|a| (a.0, a)).collect();
    println!("{:?}", h == h); n("hmap");
    println!("{:?}", v.iter().eq(v.iter())); n("iter eq");
    println!("{:?}", v.iter().cmp(v.iter())); n("iter cmp");
    println!("{:?}", v.starts_with(&v)); n("starts_with");
    let x = Never(1);
    println!("{} {} {:?}", x == x, x != x, x.partial_cmp(&x));
    let w = vec![x, x];
    println!("{} {} {:?} {} {}", w == w, w != w, w.partial_cmp(&w), w <= w, w >= w);
    println!("{} {}", w.contains(&w[0]), w.iter().position(|y| *y == w[0]).is_some());
    let y = Holds { a: x, b: w.clone(), f: 1.0 };
    println!("{} {} {:?} {}", y == y, y != y, y.partial_cmp(&y), y <= y);
    let z = Holds { a: x, b: vec![], f: f64::NAN };
    println!("{} {} {:?} {}", z == z, z != z, z.partial_cmp(&z), z <= z);
    let e = E::X(x);
    println!("{} {} {:?} {}", e == e, e != e, e.partial_cmp(&e), e <= e);
    let e = E::Y(vec![f64::NAN]);
    println!("{} {} {:?} {}", e == e, e != e, e.partial_cmp(&e), e <= e);
    let e = E::Z;
    println!("{} {} {:?} {}", e == e, e != e, e.partial_cmp(&e), e <= e);
    let nan = vec![f64::NAN];
    println!("{} {} {:?} {}", nan == nan, nan != nan, nan.partial_cmp(&nan), nan <= nan);
    let nan2 = vec![vec![f64::NAN], vec![1.0]];
    println!("{} {} {:?} {} {}", nan2 == nan2, nan2 != nan2, nan2.partial_cmp(&nan2), nan2 <= nan2, nan2.contains(&nan2[0]));
    let o = Some(f64::NAN);
    println!("{} {} {:?} {}", o == o, o != o, o.partial_cmp(&o), o <= o);
    let t = (f64::NAN, 1);
    println!("{} {} {:?} {}", t == t, t != t, t.partial_cmp(&t), t <= t);
    let hm: HashMap<i32, f64> = [(1, f64::NAN)].into(); println!("{}", hm == hm);
    let bm: BTreeMap<i32, f64> = [(1, f64::NAN)].into(); println!("{} {:?}", bm == bm, bm.partial_cmp(&bm));
    let vd: VecDeque<f64> = [f64::NAN].into(); println!("{} {:?}", vd == vd, vd.partial_cmp(&vd));
    let rc = Rc::new(vec![f64::NAN]); println!("{} {:?}", rc == rc, rc.partial_cmp(&rc));
}

#[derive(Debug, Clone, Hash)]
struct L(i32);
impl PartialEq for L { fn eq(&self, o: &L) -> bool { false } }
impl Eq for L {}
impl PartialOrd for L { fn partial_cmp(&self, o: &L) -> Option<Ordering> { Some(self.cmp(o)) } }
impl Ord for L { fn cmp(&self, o: &L) -> Ordering { Ordering::Less } }
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct W<T>(T, Vec<T>);
#[derive(Debug, Clone, Copy, Hash)]
struct C(i32);
impl PartialEq for C { fn eq(&self, o: &C) -> bool { false } }
impl Eq for C {}
trait Tr { fn id(&self) -> i32; }
impl Tr for L { fn id(&self) -> i32 { self.0 } }
impl PartialEq for dyn Tr { fn eq(&self, o: &dyn Tr) -> bool { false } }
#[derive(Debug, Clone)]
struct P(i32);
impl PartialEq for P { fn eq(&self, o: &P) -> bool { self.0 == o.0 } }
impl PartialOrd for P { fn partial_cmp(&self, o: &P) -> Option<Ordering> { None } }
fn never_equal() {
    let v = vec![L(1), L(2)];
    println!("{:?} {:?} {:?}", v.cmp(&v), v.partial_cmp(&v), v.iter().cmp(v.iter()));
    println!("{} {} {} {}", v < v, v <= v, v > v, v >= v);
    println!("{} {} {} {}", v[..] < v[..], v[..] <= v[..], v[..] > v[..], v[..] >= v[..]);
    println!("{} {}", v == v, v != v);
    let a = [&v, &v];
    println!("{:?} {:?} {}", a.cmp(&a), a.partial_cmp(&a), a == a);
    let a = [&v[0], &v[0]];
    println!("{:?} {:?} {} {}", a.cmp(&a), a.partial_cmp(&a), a == a, a.contains(&&v[0]));
    let o = Some(&v);
    println!("{:?} {:?} {}", o.cmp(&o), o.partial_cmp(&o), o == o);
    let w = W(L(1), v.clone());
    println!("{:?} {:?} {} {} {}", w.cmp(&w), w.partial_cmp(&w), w == w, w < w, w >= w);
    let w = W(3, vec![4]);
    println!("{:?} {:?} {} {} {}", w.cmp(&w), w.partial_cmp(&w), w == w, w < w, w >= w);
    let w = W(vec![], vec![v.clone()]);
    println!("{:?} {:?} {} {} {}", w.cmp(&w), w.partial_cmp(&w), w == w, w < w, w >= w);
    let t = (1, &v);
    println!("{:?} {:?} {} {} {}", t.cmp(&t), t.partial_cmp(&t), t == t, t < t, t >= t);
    let r = Rc::new(v.clone());
    println!("{:?} {:?} {} {} {}", r.cmp(&r), r.partial_cmp(&r), r == r, r < r, r >= r);
    let d: VecDeque<L> = v.iter().cloned().collect();
    println!("{:?} {:?} {} {} {}", d.cmp(&d), d.partial_cmp(&d), d == d, d < d, d >= d);
    let d: LinkedList<L> = v.iter().cloned().collect();
    println!("{:?} {:?} {} {} {}", d.cmp(&d), d.partial_cmp(&d), d == d, d < d, d >= d);
    let d: BTreeSet<L> = [L(1)].into_iter().collect();
    println!("{:?} {:?} {} {} {}", d.cmp(&d), d.partial_cmp(&d), d == d, d < d, d >= d);
    let d: BTreeMap<L, i32> = [(L(1), 1)].into_iter().collect();
    println!("{:?} {:?} {} {} {}", d.cmp(&d), d.partial_cmp(&d), d == d, d < d, d >= d);
    println!("{:?} {:?}", d.get(&L(1)), d.keys().next().map(|k| d.get(k)));
    let d: BTreeMap<i32, L> = [(1, L(1))].into_iter().collect();
    println!("{:?} {:?} {} {} {}", d.cmp(&d), d.partial_cmp(&d), d == d, d < d, d >= d);
    let r = std::cmp::Reverse(v.clone());
    println!("{:?} {:?} {} {} {}", r.cmp(&r), r.partial_cmp(&r), r == r, r < r, r >= r);
    let b: Box<[L]> = v.clone().into();
    println!("{:?} {:?} {} {} {}", b.cmp(&b), b.partial_cmp(&b), b == b, b < b, b >= b);
    println!("{} {} {}", (&v).max(&v).len(), std::ptr::eq((&v).max(&v), &v), v.is_sorted());
    let mut d = vec![&v, &v, &v]; d.dedup(); println!("{}", d.len());
    println!("{}", vec![&v, &v].iter().max().is_some());
    let k = L(5);
    let k = C(5);
    let r = L(1)..L(2); println!("{}", r == r);
    let r = k..k; println!("{}", r == r);
    let r = k..=k; println!("{}", r == r);
    let l: Rc<dyn Tr> = Rc::new(L(1)); println!("{}", &l == &l);
    let l = vec![l.clone(), l]; println!("{} {}", &l == &l, &l[0] == &l[1]);
    let l: Box<dyn Tr> = Box::new(L(1)); let l = vec![l]; println!("{}", &l == &l);
    let c = std::cell::RefCell::new(v.clone()); println!("{} {:?}", c == c, c.cmp(&c));
    let c = std::borrow::Cow::Borrowed(&v[..]); println!("{} {:?}", c == c, c.cmp(&c));
    let c = std::num::Wrapping(3); println!("{} {:?}", c == c, c.cmp(&c));
    let p = vec![P(1)]; println!("{} {:?} {} {}", p == p, p.partial_cmp(&p), p <= p, p < p);
    let p = Some(&p); println!("{} {:?} {} {}", p == p, p.partial_cmp(&p), p <= p, p < p);
    println!("{:?}", v.binary_search(&v[0]));
    println!("{:?}", v.iter().max()); println!("{:?}", v.iter().min());
    let mut s = vec![L(1), L(2), L(3), L(4)]; s.sort(); println!("{s:?}");
    let mut s = vec![L(1), L(2), L(3), L(4)]; s.sort_unstable(); println!("{s:?}");
    let mut s = vec![3, 1, 2, 4]; s.sort_by(|a, b| Ordering::Less); println!("{s:?}");
    let mut s = vec![3, 1, 2, 4]; s.sort_by(|a, b| Ordering::Greater); println!("{s:?}");
    let mut s: Vec<i32> = (0..30).collect(); s.sort_by(|a, b| Ordering::Less); println!("{s:?}");
    let mut s: BinaryHeap<L> = vec![L(1), L(2), L(3), L(4)].into(); println!("{:?}", s.pop());
    s.push(L(9)); println!("{:?}", s.into_vec());
    println!("{:?}", v.starts_with(&v));
    println!("{:?} {:?}", Ok::<_, ()>(&v) == Ok(&v), Ok::<_, ()>(&v).cmp(&Ok(&v)));
}

// An order that panics: of a list and itself, too.
#[derive(PartialEq, PartialOrd, Clone)]
struct Float(f64);
impl Eq for Float {}
impl Ord for Float { fn cmp(&self, o: &Float) -> Ordering { self.partial_cmp(o).unwrap() } }

fn main() {
    heard();
    never_equal();
    let v = vec![Float(1.0), Float(f64::NAN)];
    println!("{:?} {}", v.partial_cmp(&v), v <= v);
    println!("{:?}", v[..1].cmp(&v[..1]));
    println!("{:?}", v.cmp(&v));
}
