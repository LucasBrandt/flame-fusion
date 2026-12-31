// Which of eq, ne, partial_cmp, lt and cmp std calls where, for all of its types that compare what is in them.
use std::cell::RefCell;
use std::cmp::{Ordering, Reverse};
use std::collections::*;
use std::rc::Rc;
thread_local!(static LOG: RefCell<String> = RefCell::new(String::new()));
fn log(s: &str) { LOG.with(|l| { let mut l = l.borrow_mut(); l.push_str(s); l.push(' '); }) }
#[derive(Debug, Clone, Copy)]
struct K(i32);
impl PartialEq for K {
    fn eq(&self, o: &K) -> bool { log("eq"); self.0 == o.0 }
    fn ne(&self, o: &K) -> bool { log("ne"); self.0 != o.0 }
}
impl Eq for K {}
impl PartialOrd for K {
    fn partial_cmp(&self, o: &K) -> Option<Ordering> { log("pcmp"); self.0.partial_cmp(&o.0) }
    fn lt(&self, o: &K) -> bool { log("lt"); self.0 < o.0 }
    fn le(&self, o: &K) -> bool { log("le"); self.0 <= o.0 }
    fn gt(&self, o: &K) -> bool { log("gt"); self.0 > o.0 }
    fn ge(&self, o: &K) -> bool { log("ge"); self.0 >= o.0 }
}
impl Ord for K {
    fn cmp(&self, o: &K) -> Ordering { log("cmp"); self.0.cmp(&o.0) }
    fn max(self, o: K) -> K { log("max"); if self.0 > o.0 { self } else { o } }
    fn min(self, o: K) -> K { log("min"); if self.0 > o.0 { o } else { self } }
    fn clamp(self, a: K, b: K) -> K { log("clamp"); if self.0 < a.0 { a } else if self.0 > b.0 { b } else { self } }
}
#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Debug)]
struct D(K, K);
#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Debug)]
enum E { A(K), B { x: K, y: K }, C }
fn show(what: &str) { let l = LOG.with(|l| std::mem::take(&mut *l.borrow_mut())); println!("{}: {}", what, l); }
macro_rules! t { ($name:expr, $a:expr, $b:expr) => {{
    let (a, b) = ($a, $b);
    let r = a == b; show(&format!("{} == {}", $name, r));
    let r = a != b; show(&format!("{} != {}", $name, r));
}} }
macro_rules! o { ($name:expr, $a:expr, $b:expr) => {{
    let (a, b) = ($a, $b);
    let r = a < b; show(&format!("{} < {}", $name, r));
    let r = a <= b; show(&format!("{} <= {}", $name, r));
    let r = a > b; show(&format!("{} > {}", $name, r));
    let r = a >= b; show(&format!("{} >= {}", $name, r));
    let r = a.partial_cmp(&b); show(&format!("{} partial_cmp {:?}", $name, r));
}} }
macro_rules! c { ($name:expr, $a:expr, $b:expr) => {{
    t!($name, $a, $b); o!($name, $a, $b);
    let (a, b) = ($a, $b);
    let r = a.cmp(&b); show(&format!("{} cmp {:?}", $name, r));
    let r = Ord::max(&a, &b) == &a; show(&format!("{} max {:?}", $name, r));
    let r = Ord::min(&a, &b) == &a; show(&format!("{} min {:?}", $name, r));
}} }
fn v(n: &[i32]) -> Vec<K> { n.iter().map(|i| K(*i)).collect() }
fn main() {
    for (n, x, y) in [("same", [1, 2], [1, 2]), ("first", [1, 2], [2, 2]), ("last", [1, 3], [1, 2])] {
        println!("--- {}", n);
        c!("vec", v(&x), v(&y));
        c!("slice", &v(&x)[..], &v(&y)[..]);
        c!("array", [K(x[0]), K(x[1])], [K(y[0]), K(y[1])]);
        t!("vec/array", v(&x), [K(y[0]), K(y[1])]);
        t!("vec/slice", v(&x), &v(&y)[..]);
        c!("tuple", (K(x[0]), K(x[1])), (K(y[0]), K(y[1])));
        c!("option", Some(K(x[0])), Some(K(y[0])));
        c!("option/none", Some(K(x[0])), None);
        c!("result", Ok::<K, K>(K(x[0])), Ok::<K, K>(K(y[0])));
        c!("result err", Err::<K, K>(K(x[1])), Err::<K, K>(K(y[1])));
        c!("ref", &K(x[0]), &K(y[0]));
        c!("box", Box::new(K(x[0])), Box::new(K(y[0])));
        c!("rc", Rc::new(K(x[0])), Rc::new(K(y[0])));
        c!("arc", std::sync::Arc::new(K(x[0])), std::sync::Arc::new(K(y[0])));
        c!("reverse", Reverse(K(x[0])), Reverse(K(y[0])));
        c!("cell", std::cell::Cell::new(K(x[0])), std::cell::Cell::new(K(y[0])));
        c!("refcell", RefCell::new(K(x[0])), RefCell::new(K(y[0])));
        c!("list", LinkedList::from([K(x[0]), K(x[1])]), LinkedList::from([K(y[0]), K(y[1])]));
        c!("deque", VecDeque::from([K(x[0]), K(x[1])]), VecDeque::from([K(y[0]), K(y[1])]));
        t!("deque/vec", VecDeque::from([K(x[0]), K(x[1])]), v(&y));
        c!("btreemap", BTreeMap::from([(1, K(x[0])), (2, K(x[1]))]), BTreeMap::from([(1, K(y[0])), (2, K(y[1]))]));
        t!("hashmap", HashMap::from([(1, K(x[0]))]), HashMap::from([(1, K(y[0]))]));
        c!("derived", D(K(x[0]), K(x[1])), D(K(y[0]), K(y[1])));
        c!("enum", E::A(K(x[0])), E::A(K(y[0])));
        c!("enum2", E::B { x: K(x[0]), y: K(x[1]) }, E::B { x: K(y[0]), y: K(y[1]) });
        c!("enum3", E::C, E::A(K(y[1])));
        c!("nested", vec![Some(D(K(x[0]), K(x[1])))], vec![Some(D(K(y[0]), K(y[1])))]);
        c!("nested tuple", ((K(x[0]), 1), [K(x[1])]), ((K(y[0]), 1), [K(y[1])]));
        t!("range", K(x[0])..K(x[1]), K(y[0])..K(y[1]));
        t!("range=", K(x[0])..=K(x[1]), K(y[0])..=K(y[1]));
        t!("bound", std::ops::Bound::Included(K(x[0])), std::ops::Bound::Included(K(y[0])));
        t!("cow", std::borrow::Cow::Borrowed(&K(x[0])), std::borrow::Cow::Owned::<K>(K(y[0])));
        t!("wrapping", std::num::Wrapping(K(x[0])), std::num::Wrapping(K(y[0])));
        t!("poll", std::task::Poll::Ready(K(x[0])), std::task::Poll::Ready(K(y[0])));
        t!("control", std::ops::ControlFlow::<K, K>::Break(K(x[0])), std::ops::ControlFlow::<K, K>::Break(K(y[0])));
        t!("mandrop", std::mem::ManuallyDrop::new(K(x[0])), std::mem::ManuallyDrop::new(K(y[0])));
        t!("once", { let c = std::cell::OnceCell::new(); c.set(K(x[0])).unwrap(); c }, { let c = std::cell::OnceCell::new(); c.set(K(y[0])).unwrap(); c });
    }
    c!("shorter", v(&[1]), v(&[1, 2]));
    c!("shorter slice", &v(&[1])[..], &v(&[1, 2])[..]);
    c!("shorter deque", VecDeque::from(v(&[1])), VecDeque::from(v(&[1, 2])));
    c!("shorter list", v(&[1]).into_iter().collect::<LinkedList<_>>(), v(&[1, 2]).into_iter().collect::<LinkedList<_>>());
    c!("shorter btree", BTreeMap::from([(1, K(1))]), BTreeMap::from([(1, K(1)), (2, K(2))]));
}
