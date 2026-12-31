// `O::from_iter(items)` and `collect()` for what else has a FromIterator: (), Option, Result, Rc<[T]>, Box<[T]>, Cow.
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;
fn many<X: Clone, O: FromIterator<X>>(x: X, n: usize) -> O {
    let mut all = Vec::new();
    for _ in 0..n { all.push(x.clone()); }
    O::from_iter(all)
}
struct Graph { edges: Vec<(usize, usize)>, count: usize }
type Nodes<'a, N> = Cow<'a, [N]>;
impl Graph {
    fn nodes<'a>(&'a self) -> Nodes<'a, usize> { (0..self.count).collect() }
    fn edges<'a>(&'a self) -> Nodes<'a, &'a (usize, usize)> { self.edges.iter().collect() }
}
#[derive(Clone, Debug)]
struct Loud(u8);
impl Drop for Loud { fn drop(&mut self) { print!("d{} ", self.0); } }
fn main() {
    many::<_, ()>((), 3);
    let v: Vec<char> = many('x', 3);
    let s: String = many('y', 3);
    let o: Option<Vec<i32>> = many(Some(1), 2);
    let r: Result<String, i32> = many(Ok::<_, i32>("ab"), 2);
    let e: Result<Vec<u8>, i32> = many(Err(7), 2);
    println!("{:?} {:?} {:?} {:?} {:?}", v, s, o, r, e);
    let rc: Rc<[u8]> = many(5, 2);
    let arc: Arc<[u8]> = many(6, 2);
    let b: Box<[u8]> = many(7, 2);
    println!("{:?} {:?} {:?}", rc, arc, b);
    println!("{:?}", <()>::from_iter([(), ()]));
    println!("{:?}", Option::<Vec<_>>::from_iter([Some(1u8), None]));
    println!("{:?}", <Result<BTreeMap<_, _>, String>>::from_iter([Ok((1, 'a')), Ok((2, 'b'))]));
    println!("{:?}", <Rc<[_]>>::from_iter("abc".chars()));
    let made: Vec<Option<String>> = vec![vec![Some('a'), Some('b')], vec![None]].into_iter().map(Option::from_iter).collect();
    println!("{:?}", made);
    let g = Graph { edges: vec![(0, 1), (1, 2)], count: 3 };
    println!("{:?} {:?}", g.nodes(), g.edges());
    let mut own = g.nodes();
    own.to_mut().push(9);
    println!("{:?} {} {}", own, own.len(), matches!(g.nodes(), Cow::Owned(_)));
    let c: Cow<str> = "héj".chars().rev().collect();
    let d: Cow<str> = ["a", "b"].into_iter().collect();
    let e: Cow<'static, str> = vec!["c".to_string(), "d".to_string()].into_iter().collect();
    println!("{} {} {} {}", c, d, e, matches!(d, Cow::Owned(_)));
    let f = Cow::<str>::from_iter(['p', 'q']);
    let n: Cow<[u8]> = Cow::from_iter([3, 4]);
    println!("{} {:?}", f, n);
    let w: Option<Cow<str>> = [Some('a'), Some('z')].into_iter().collect();
    println!("{:?}", w);
    let few = [Loud(1), Loud(2)];
    let c: Cow<[Loud]> = few.iter().cloned().map(|x| Loud(x.0 + 10)).collect();
    println!("{:?}", c);
    drop(c);
    println!("one");
    let o = Option::<Vec<Loud>>::from_iter([Some(Loud(21)), None, Some(Loud(23))]);
    println!("{:?}", o);
    let r = Result::<Vec<Loud>, Loud>::from_iter([Ok(Loud(31)), Err(Loud(32)), Ok(Loud(33))]);
    println!("{:?}", r);
    let rc = <Rc<[Loud]>>::from_iter(few.iter().cloned());
    println!("{:?}", rc);
}
