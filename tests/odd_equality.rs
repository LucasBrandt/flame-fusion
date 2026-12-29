use std::cell::Cell;
use std::collections::*;
use std::rc::Rc;
thread_local! { static N: Cell<u32> = Cell::new(0); }
fn n() -> u32 { N.with(|n| n.replace(0)) }
#[derive(Debug, Clone, Copy)]
enum Never { A, B(i32) }
impl PartialEq for Never { fn eq(&self, _: &Never) -> bool { N.with(|n| n.set(n.get() + 1)); false } }
#[derive(Debug, Clone, Copy)]
struct Unit;
impl PartialEq for Unit { fn eq(&self, _: &Unit) -> bool { N.with(|n| n.set(n.get() + 1)); false } }
#[derive(Debug, Clone)]
struct S(i32);
impl PartialEq for S { fn eq(&self, o: &S) -> bool { N.with(|n| n.set(n.get() + 1)); self.0 != o.0 } }
#[derive(PartialEq, Debug, Clone)]
struct D { a: Never, b: i32 }
#[derive(PartialEq, Debug, Clone)]
enum E { X(Never), Y { u: Unit }, Z }
#[derive(PartialEq, Debug, Clone)]
struct G<T>(T, Vec<T>);
fn main() {
    let a = Never::A;
    println!("{} {} {}", a == a, a != a, n());
    println!("{} {} {}", [a] == [a], [a] != [a], n());
    println!("{} {}", vec![a, a] == vec![a, a], n());
    println!("{} {}", (a, 1) == (a, 1), n());
    println!("{} {}", (1, a) != (1, a), n());
    println!("{} {}", Some(a) == Some(a), n());
    println!("{} {}", Ok::<Never, ()>(a) == Ok(a), n());
    println!("{} {}", D { a, b: 1 } == D { a, b: 1 }, n());
    println!("{} {}", E::X(a) == E::X(a), n());
    println!("{} {}", E::Y { u: Unit } != E::Y { u: Unit }, n());
    println!("{} {}", E::Z == E::Z, n());
    println!("{} {}", G(a, vec![]) == G(a, vec![]), n());
    println!("{} {}", G(1, vec![2]) == G(1, vec![2]), n());
    let s = S(1); let v = vec![s.clone(), s.clone()]; 
    println!("{} {}", v == v, n());
    println!("{} {}", &v[..] == &v[..], n());
    println!("{} {}", v.contains(&s), n());
    println!("{} {}", [a, a].contains(&a), n());
    println!("{:?} {}", v.iter().position(|x| *x == s), n());
    println!("{} {}", v.iter().eq(v.iter()), n());
    println!("{} {}", v.starts_with(&[s.clone()]), n());
    let d: VecDeque<Never> = [a, a].into(); println!("{} {}", d == d, n());
    let l: LinkedList<Never> = [a, a].into(); println!("{} {}", l == l, n());
    let m: HashMap<i32, Never> = [(1, a)].into(); println!("{} {}", m == m, n());
    let m: BTreeMap<i32, Never> = [(1, a)].into(); println!("{} {}", m == m, n());
    println!("{} {}", Rc::new(a) == Rc::new(a), n());
    let r = Rc::new(S(1)); println!("{} {}", r == r, n());
    println!("{} {}", Box::new(a) == Box::new(a), n());
    println!("{} {}", Cell::new(a) == Cell::new(a), n());
    println!("{} {}", std::cell::RefCell::new(a) == std::cell::RefCell::new(a), n());
    println!("{} {}", [[a]] == [[a]], n());
    println!("{} {}", Some(&a) == Some(&a), n());
    println!("{} {}", [Some(Unit)] == [Some(Unit)], n());
    println!("{} {}", std::cmp::Reverse(a) == std::cmp::Reverse(a), n());
    println!("{} {}", std::task::Poll::Ready(a) == std::task::Poll::Ready(a), n());
    println!("{} {}", std::ops::Bound::Included(a) == std::ops::Bound::Included(a), n());
    let mut w = vec![a, a, Never::B(1)]; w.dedup(); println!("{} {}", w.len(), n());
    println!("{:?} {}", [a, a, Never::B(2)].split(|x| *x == a).count(), n());
    println!("{:?} {}", f64::NAN == f64::NAN, [f64::NAN] == [f64::NAN]);
    let nan = f64::NAN; let q = [nan, 1.0]; println!("{} {} {}", q == q, Some(nan) == Some(nan), (nan, 1) == (nan, 1));
    let q = vec![nan]; println!("{} {} {}", q == q, q.contains(&nan), q.iter().any(|x| *x == nan));
    #[derive(PartialEq, Clone)] struct F(f64, Option<f32>); let f = F(nan, Some(1.0)); println!("{} {}", f == f, vec![f.clone()] == vec![f.clone()]);
    let m: HashMap<i32, f64> = [(1, nan)].into(); println!("{}", m == m);
    let z = Rc::new(nan); println!("{}", z == z); let z = Rc::new(F(nan, None)); println!("{}", z == z);
    println!("{}", assert_all(&[a]));
    match a { Never::A => println!("A"), Never::B(_) => {} }
}
fn assert_all<T: PartialEq>(x: &[T]) -> bool { x == x }
