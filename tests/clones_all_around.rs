// Whoever clones a container clones what is in it, by the program's own `clone`: a `Box<dyn Shape>` with one is not what is in the Box.
use std::borrow::Cow;
use std::cell::{Cell, OnceCell, RefCell};
use std::cmp::Reverse;
use std::collections::*;
use std::mem::ManuallyDrop;
use std::num::Wrapping;
use std::ops::{Bound, ControlFlow};
use std::pin::Pin;
use std::rc::Rc;
use std::sync::{Arc, OnceLock};
use std::task::Poll;

trait Shape {
    fn n(&self) -> u32;
    fn dup(&self) -> Box<dyn Shape>;
    fn poke(&self);
}
struct Circle(Cell<u32>);
impl Shape for Circle {
    fn n(&self) -> u32 {
        self.0.get()
    }
    fn dup(&self) -> Box<dyn Shape> {
        Box::new(Circle(Cell::new(self.0.get() + 100)))
    }
    fn poke(&self) {
        self.0.set(self.0.get() + 1)
    }
}
impl Clone for Box<dyn Shape> {
    fn clone(&self) -> Self {
        print!("box{} ", self.n());
        (**self).dup()
    }
}

struct Plain(Cell<u32>);
impl Clone for Box<Plain> {
    fn clone(&self) -> Self {
        print!("plain{} ", self.0.get());
        Box::new(Plain(Cell::new(self.0.get() + 100)))
    }
}

struct Own(Cell<u32>);
impl Clone for Own {
    fn clone(&self) -> Self {
        print!("own{} ", self.0.get());
        Own(Cell::new(self.0.get() + 100))
    }
}

enum Pick {
    A(Cell<u32>),
    #[allow(dead_code)]
    B,
}
impl Clone for Pick {
    fn clone(&self) -> Self {
        match self {
            Pick::A(c) => {
                print!("pick{} ", c.get());
                Pick::A(Cell::new(c.get() + 100))
            }
            Pick::B => Pick::B,
        }
    }
}

#[derive(Clone)]
struct Derived {
    x: Box<dyn Shape>,
    y: u8,
}
#[derive(Clone)]
enum Gen<T> {
    One(T),
    #[allow(dead_code)]
    Two,
}

trait Probe: Clone + Unpin + 'static {
    fn make(n: u32) -> Self;
    fn n(&self) -> u32;
    fn poke(&self);
}
impl Probe for Box<dyn Shape> {
    fn make(n: u32) -> Self {
        Box::new(Circle(Cell::new(n)))
    }
    fn n(&self) -> u32 {
        (**self).n()
    }
    fn poke(&self) {
        (**self).poke()
    }
}
impl Probe for Box<Plain> {
    fn make(n: u32) -> Self {
        Box::new(Plain(Cell::new(n)))
    }
    fn n(&self) -> u32 {
        self.0.get()
    }
    fn poke(&self) {
        self.0.set(self.0.get() + 1)
    }
}
impl Probe for Own {
    fn make(n: u32) -> Self {
        Own(Cell::new(n))
    }
    fn n(&self) -> u32 {
        self.0.get()
    }
    fn poke(&self) {
        self.0.set(self.0.get() + 1)
    }
}
impl Probe for Pick {
    fn make(n: u32) -> Self {
        Pick::A(Cell::new(n))
    }
    fn n(&self) -> u32 {
        match self {
            Pick::A(c) => c.get(),
            _ => 0,
        }
    }
    fn poke(&self) {
        if let Pick::A(c) = self {
            c.set(c.get() + 1)
        }
    }
}
impl Probe for Derived {
    fn make(n: u32) -> Self {
        Derived { x: Probe::make(n), y: 1 }
    }
    fn n(&self) -> u32 {
        self.x.n() + self.y as u32 - 1
    }
    fn poke(&self) {
        self.x.poke()
    }
}
impl<T: Probe> Probe for Gen<T> {
    fn make(n: u32) -> Self {
        Gen::One(T::make(n))
    }
    fn n(&self) -> u32 {
        match self {
            Gen::One(x) => x.n(),
            _ => 0,
        }
    }
    fn poke(&self) {
        if let Gen::One(x) = self {
            x.poke()
        }
    }
}
impl<T: Probe> Probe for (T, u8) {
    fn make(n: u32) -> Self {
        (T::make(n), 1)
    }
    fn n(&self) -> u32 {
        self.0.n()
    }
    fn poke(&self) {
        self.0.poke()
    }
}
impl Probe for &'static Cell<u32> {
    fn make(n: u32) -> Self {
        Box::leak(Box::new(Cell::new(n)))
    }
    fn n(&self) -> u32 {
        self.get()
    }
    fn poke(&self) {
        self.set(self.get() + 1)
    }
}
impl Probe for Rc<Cell<u32>> {
    fn make(n: u32) -> Self {
        Rc::new(Cell::new(n))
    }
    fn n(&self) -> u32 {
        self.get()
    }
    fn poke(&self) {
        self.set(self.get() + 1)
    }
}

fn show<'a, T: Probe>(what: &str, it: impl IntoIterator<Item = &'a T>) {
    println!(
        "{what}: {}",
        it.into_iter().map(|x| x.n().to_string()).collect::<Vec<_>>().join(" ")
    );
}
fn m<T: Probe>(n: u32) -> T {
    T::make(n)
}

fn op0<T: Probe>() {
    // 0
    let a = m::<T>(1);
    let b = a.clone();
    let c = Clone::clone(&a);
    let d = <T as Clone>::clone(&a);
    let e = T::clone(&a);
    a.poke();
    show("plain", [&a, &b, &c, &d, &e]);
}
fn op1<T: Probe>() {
    // 1
    let a = vec![m::<T>(1), m(2)];
    let b = a.clone();
    let c = Clone::clone(&a);
    a[0].poke();
    show("vec", b.iter().chain(&c));
}
fn op2<T: Probe>() {
    // 2
    let a = Some(m::<T>(1));
    let b = a.clone();
    let c = Clone::clone(&a);
    let d = a.as_ref().cloned();
    a.as_ref().unwrap().poke();
    show("option", b.iter().chain(&c).chain(&d));
}
fn op3<T: Probe>() {
    // 3
    let a: Result<T, T> = Ok(m::<T>(1));
    let b = a.clone();
    let c = a.as_ref().cloned().map_err(|_| 0);
    let e: Result<u8, T> = Err(m(3));
    let f = e.clone();
    a.as_ref().ok().unwrap().poke();
    show("result", b.iter().chain(&c));
    show("err", [f.as_ref().err().unwrap()]);
}
fn op4<T: Probe>() {
    // 4
    let a = [m::<T>(1), m(2)];
    let b = a.clone();
    a[1].poke();
    show("array", &b);
}
fn op5<T: Probe>() {
    // 5
    let a = (m::<T>(1), 5, m::<T>(2));
    let b = a.clone();
    a.0.poke();
    show("tuple", [&b.0, &b.2]);
}
fn op6<T: Probe>() {
    // 6
    let a: VecDeque<T> = [m::<T>(1), m(2)].into();
    let b = a.clone();
    a[1].poke();
    show("deque", &b);
}
fn op7<T: Probe>() {
    // 7
    let a: LinkedList<T> = [m::<T>(1), m(2)].into();
    let b = a.clone();
    a.front().unwrap().poke();
    show("list", &b);
}
fn op8<T: Probe>() {
    // 8
    let a: BTreeMap<u8, T> = [(1, m::<T>(1)), (2, m(2))].into();
    let b = a.clone();
    a[&1].poke();
    show("btree", b.values());
}
fn op9<T: Probe>() {
    // 9
    let a: HashMap<u8, T> = [(1, m::<T>(1))].into();
    let b = a.clone();
    a[&1].poke();
    show("hash", b.values());
}
fn op10<T: Probe>() {
    // 10
    let a = RefCell::new(m::<T>(1));
    let b = a.clone();
    a.borrow().poke();
    show("refcell", [&*b.borrow()]);
}
fn op11<T: Probe>() {
    // 11
    let a = OnceCell::new();
    let _ = a.set(m::<T>(1));
    let b = a.clone();
    a.get().unwrap().poke();
    show("oncecell", b.get());
}
fn op12<T: Probe>() {
    // 12
    let a = OnceLock::new();
    let _ = a.set(m::<T>(1));
    let b = a.clone();
    a.get().unwrap().poke();
    show("oncelock", b.get());
}
fn op13<T: Probe>() {
    // 13
    let a = ManuallyDrop::new(m::<T>(1));
    let b = a.clone();
    a.poke();
    show("manually", [&*b]);
}
fn op14<T: Probe>() {
    // 14
    let a = Bound::Included(m::<T>(1));
    let b = a.clone();
    let c = a.as_ref().cloned();
    if let Bound::Included(x) = &a {
        x.poke()
    }
    if let (Bound::Included(x), Bound::Included(y)) = (&b, &c) {
        show("bound", [x, y])
    }
}
fn op15<T: Probe>() {
    // 15
    let a: ControlFlow<T, T> = ControlFlow::Break(m::<T>(1));
    let b = a.clone();
    if let ControlFlow::Break(x) = &a {
        x.poke()
    }
    if let ControlFlow::Break(x) = &b {
        show("flow", [x])
    }
}
fn op16<T: Probe>() {
    // 16
    let a = Poll::Ready(m::<T>(1));
    let b = a.clone();
    if let Poll::Ready(x) = &a {
        x.poke()
    }
    if let Poll::Ready(x) = &b {
        show("poll", [x])
    }
}
fn op17<T: Probe>() {
    // 17
    let a = m::<T>(1)..m::<T>(2);
    let b = a.clone();
    a.start.poke();
    show("range", [&b.start, &b.end]);
}
fn op18<T: Probe>() {
    // 18
    let a = m::<T>(1)..=m::<T>(2);
    let b = a.clone();
    a.start().poke();
    show("rangeinc", [b.start(), b.end()]);
}
fn op19<T: Probe>() {
    // 19
    let a = m::<T>(1)..;
    let b = a.clone();
    a.start.poke();
    show("rangefrom", [&b.start]);
}
fn op20<T: Probe>() {
    // 20
    let a = ..m::<T>(1);
    let b = a.clone();
    a.end.poke();
    show("rangeto", [&b.end]);
}
fn op21<T: Probe>() {
    // 21
    let a = Wrapping(m::<T>(1));
    let b = a.clone();
    a.0.poke();
    show("wrapping", [&b.0]);
}
fn op22<T: Probe>() {
    // 22
    let a = Reverse(m::<T>(1));
    let b = a.clone();
    a.0.poke();
    show("reverse", [&b.0]);
}
fn op23<T: Probe>() {
    // 23
    let a = Box::new(m::<T>(1));
    let b = a.clone();
    a.poke();
    show("box", [&*b]);
}
fn op24<T: Probe>() {
    // 24
    let a: Box<[T]> = vec![m::<T>(1), m(2)].into();
    let b = a.clone();
    a[0].poke();
    show("boxslice", b.iter());
}
fn op25<T: Probe>() {
    // 25
    let a = Rc::new(m::<T>(1));
    let mut b = a.clone();
    show("rc", [&*b]);
    Rc::make_mut(&mut b);
    a.poke();
    show("make_mut", [&*a, &*b]);
    let c = b.clone();
    let d = Rc::unwrap_or_clone(b);
    c.poke();
    show("unwrap_or_clone", [&*c, &d]);
    show("unwrap_or_clone2", [&Rc::unwrap_or_clone(c)]);
}
fn op26<T: Probe>() {
    // 26
    let a = Arc::new(m::<T>(1));
    let mut b = a.clone();
    Arc::make_mut(&mut b);
    a.poke();
    show("make_mut", [&*a, &*b]);
    let c = b.clone();
    let d = Arc::unwrap_or_clone(b);
    c.poke();
    show("unwrap_or_clone", [&*c, &d]);
}
fn op27<T: Probe>() {
    // 27
    let a: Rc<[T]> = vec![m::<T>(1), m(2)].into();
    let mut b = a.clone();
    Rc::make_mut(&mut b);
    a[0].poke();
    show("make_mut slice", b.iter());
}
fn op28<T: Probe>() {
    // 28
    let v = [m::<T>(1), m(2)];
    let a: Cow<[T]> = Cow::Borrowed(&v);
    let b = a.clone();
    let c = a.clone().into_owned();
    let mut d = a.clone();
    d.to_mut();
    let e = d.clone();
    v[0].poke();
    d[1].poke();
    show("cow", b.iter().chain(&c).chain(d.iter()).chain(e.iter()));
}
fn op29<T: Probe>() {
    // 29
    let v = m::<T>(1);
    let a: Cow<T> = Cow::Borrowed(&v);
    let c = a.clone().into_owned();
    let mut d = a.clone();
    d.to_mut();
    let e = d.clone();
    v.poke();
    d.poke();
    show("cow1", [&*a, &c, &*d, &*e]);
}
fn op30<T: Probe>() {
    // 30
    let v = vec![m::<T>(1), m(2)];
    let a: Vec<T> = v.iter().cloned().collect();
    let b = v.to_vec();
    let c = v[..].to_vec();
    let d = v[1..].to_vec();
    let e = v.as_slice().to_owned();
    v[1].poke();
    show("vec1", a.iter().chain(&b).chain(&c).chain(&d).chain(&e));
}
fn op31<T: Probe>() {
    // 31
    let v = vec![m::<T>(1); 3];
    show("vec!", &v);
    v[0].poke();
    show("vec!", &v);
}
fn op32<T: Probe>() {
    // 32
    let mut v = vec![m::<T>(1)];
    v.resize(3, m(2));
    v[1].poke();
    v[2].poke();
    show("resize", &v);
    v.resize(1, m(5));
    show("resize down", &v);
}
fn op33<T: Probe>() {
    // 33
    let v = vec![m::<T>(1), m(2)];
    let mut w = vec![m::<T>(3)];
    w.extend_from_slice(&v);
    v[0].poke();
    show("extend", &w);
    w.extend_from_within(1..);
    w[1].poke();
    show("within", &w);
    w.extend_from_within(..=0);
    show("within2", &w);
}
fn op34<T: Probe>() {
    // 34
    let v = vec![m::<T>(1), m(2)];
    let mut w = vec![m::<T>(3)];
    w.extend(v.iter().cloned());
    v[0].poke();
    show("extend cloned", &w);
}
fn op35<T: Probe>() {
    // 35
    let mut w = vec![m::<T>(3), m(4), m(5)];
    w.fill(m(7));
    w[2].poke();
    show("fill", &w);
}
fn op36<T: Probe>() {
    // 36
    let v = [m::<T>(1), m(2)];
    let mut w = vec![m::<T>(3), m(4), m(5)];
    w[1..].clone_from_slice(&v);
    v[0].poke();
    show("clone_from_slice", &w);
}
fn op37<T: Probe>() {
    // 37
    let v = vec![m::<T>(1), m(2)];
    let mut w = vec![m::<T>(3), m(4), m(5)];
    w.clone_from(&v);
    v[0].poke();
    show("clone_from", &w);
    let mut w: Vec<T> = vec![];
    w.clone_from(&v);
    show("clone_from", &w);
}
fn op38<T: Probe>() {
    // 38
    let v = Some(m::<T>(1));
    let mut w = Some(m::<T>(2));
    w.clone_from(&v);
    v.as_ref().unwrap().poke();
    show("clone_from option", w.iter());
    let mut u = None;
    u.clone_from(&v);
    show("clone_from option", u.iter());
}
fn op39<T: Probe>() {
    // 39
    let v: Box<[T]> = vec![m::<T>(1), m(2)].into();
    let mut w: Box<[T]> = vec![m::<T>(2)].into();
    w.clone_from(&v);
    v[0].poke();
    show("clone_from box slice", w.iter());
}
fn op40<T: Probe>() {
    // 40
    let v: VecDeque<T> = [m::<T>(1), m(2)].into();
    let mut w: VecDeque<T> = [m::<T>(2)].into();
    w.clone_from(&v);
    v[0].poke();
    show("clone_from deque", &w);
}
fn op41<T: Probe>() {
    // 41
    let v: LinkedList<T> = [m::<T>(1), m(2)].into();
    let mut w: LinkedList<T> = [m::<T>(2)].into();
    w.clone_from(&v);
    v.front().unwrap().poke();
    show("clone_from list", &w);
}
fn op42<T: Probe>() {
    // 42
    let v: BTreeMap<u8, T> = [(1, m::<T>(1)), (2, m(2))].into();
    let mut w = BTreeMap::new();
    w.clone_from(&v);
    v[&1].poke();
    show("clone_from map", w.values());
}
fn op43<T: Probe>() {
    // 43
    let v: HashMap<u8, T> = [(1, m::<T>(1))].into();
    let mut w = HashMap::new();
    w.clone_from(&v);
    v[&1].poke();
    show("clone_from hash", w.values());
}
fn op44<T: Probe>() {
    // 44
    let v = [m::<T>(1), m(2)];
    let mut w = [m::<T>(3), m(4)];
    w.clone_from(&v);
    v[1].poke();
    show("clone_from array", &w);
}
fn op45<T: Probe>() {
    // 45
    let v = (m::<T>(1), 7);
    let mut w = (m::<T>(3), 8);
    w.clone_from(&v);
    v.0.poke();
    show("clone_from tuple", [&w.0]);
}
fn op46<T: Probe>() {
    // 46
    let v = RefCell::new(m::<T>(1));
    v.borrow().poke();
    let w = {
        let mut w = RefCell::new(m::<T>(3));
        w.clone_from(&v);
        w
    };
    show("clone_from refcell", [&*w.borrow()]);
}
fn op47<T: Probe>() {
    // 47
    let v = Rc::new(m::<T>(1));
    let mut w = Rc::new(m::<T>(3));
    w.clone_from(&v);
    v.poke();
    show("clone_from rc", [&*w]);
}
fn op48<T: Probe>() {
    // 48
    let v = [m::<T>(1), m(2)];
    let mut w = vec![m::<T>(3)];
    v[..].clone_into(&mut w);
    v[0].poke();
    show("clone_into", &w);
}
fn op49<T: Probe>() {
    // 49
    let v = [m::<T>(1), m(2)];
    let w = [&v[..], &v[1..]].concat();
    v[1].poke();
    show("concat", &w);
    let w = [vec![m::<T>(1)], vec![m(2)]].concat();
    show("concat", &w);
}
fn op50<T: Probe>() {
    // 50
    let v = [m::<T>(1), m(2)];
    let s = m::<T>(9);
    let w = [&v[..], &v[1..]].join(&s);
    v[1].poke();
    s.poke();
    show("join", &w);
    let w = [&v[..], &v[..]].join(&v[..]);
    show("join", &w);
}
fn op51<T: Probe>() {
    // 51
    let v = Some(&*Box::leak(Box::new(m::<T>(1))));
    let w = v.cloned();
    let x: Vec<T> = v.into_iter().cloned().collect();
    v.unwrap().poke();
    show("opt cloned", w.iter().chain(&x));
}
fn op52<T: Probe>() {
    // 52
    let v = [m::<T>(1), m(2)];
    let w = std::array::from_fn::<T, 2, _>(|i| v[i].clone());
    let x = v.each_ref().map(|x| x.clone());
    let y = v.each_ref().map(Clone::clone);
    let z: Vec<T> = v.iter().map(T::clone).collect();
    let u: Vec<T> = v.iter().map(Clone::clone).collect();
    v[0].poke();
    show("arr", w.iter().chain(&x).chain(&y).chain(&z).chain(&u));
}
fn op53<T: Probe>() {
    // 53
    let v = [m::<T>(1), m(2)];
    let a: Vec<T> = Vec::from(&v[..]);
    let b: Vec<T> = v[..].into();
    let c: Box<[T]> = Box::from(&v[..]);
    let d: Rc<[T]> = Rc::from(&v[..]);
    let e: Vec<T> = (&v).into();
    let f: Vec<T> = Vec::from(&v);
    v[0].poke();
    show("from slice", a.iter().chain(&b).chain(c.iter()).chain(d.iter()).chain(&e).chain(&f));
}
fn op54<T: Probe>() {
    // 54
    let v = [m::<T>(1), m(2)];
    let a = v.first().cloned().unwrap_or_else(|| m(3));
    let b = v.last().map(|x| x.clone());
    let c = v.iter().rev().cloned().next();
    let d = v.iter().cloned().last();
    let e = v.iter().cloned().nth(1);
    let f = v.iter().cloned().rev().nth(1);
    v[0].poke();
    show("few", [&a].into_iter().chain(&b).chain(&c).chain(&d).chain(&e).chain(&f));
}
fn op55<T: Probe>() {
    // 55
    let a: Vec<T> = std::iter::repeat(m::<T>(1)).take(2).collect();
    show("repeat", &a);
    let a: Vec<T> = std::iter::repeat_n(m::<T>(1), 3).collect();
    show("repeat_n", &a);
    let mut it = std::iter::repeat_n(m::<T>(1), 3);
    it.next();
    let j = it.clone();
    show("repeat_n rest", &j.collect::<Vec<_>>());
}
fn op56<T: Probe>() {
    // 56
    let a: (Vec<T>, Option<[T; 1]>) = (vec![m(1)], Some([m(2)]));
    let b = a.clone();
    a.0[0].poke();
    a.1.as_ref().unwrap()[0].poke();
    show("nested", b.0.iter().chain(b.1.as_ref().unwrap()));
}
fn op57<T: Probe>() {
    // 57
    let a: HashMap<u8, Vec<(T, u8)>> = [(1, vec![(m(1), 1)])].into();
    let b = a.clone();
    a[&1][0].0.poke();
    show("nested2", [&b[&1][0].0]);
}
fn op58<T: Probe>() {
    // 58
    let a: Vec<T> = vec![m(1), m(2), m(3)];
    let mut w = VecDeque::new();
    w.extend(a.iter().cloned());
    w.resize(5, m(8));
    a[0].poke();
    show("deque", &w);
}
fn all<T: Probe>() {
    println!("-- 0");
    op0::<T>();
    println!("-- 1");
    op1::<T>();
    println!("-- 2");
    op2::<T>();
    println!("-- 3");
    op3::<T>();
    println!("-- 4");
    op4::<T>();
    println!("-- 5");
    op5::<T>();
    println!("-- 6");
    op6::<T>();
    println!("-- 7");
    op7::<T>();
    println!("-- 8");
    op8::<T>();
    println!("-- 9");
    op9::<T>();
    println!("-- 10");
    op10::<T>();
    println!("-- 11");
    op11::<T>();
    println!("-- 12");
    op12::<T>();
    println!("-- 13");
    op13::<T>();
    println!("-- 14");
    op14::<T>();
    println!("-- 15");
    op15::<T>();
    println!("-- 16");
    op16::<T>();
    println!("-- 17");
    op17::<T>();
    println!("-- 18");
    op18::<T>();
    println!("-- 19");
    op19::<T>();
    println!("-- 20");
    op20::<T>();
    println!("-- 21");
    op21::<T>();
    println!("-- 22");
    op22::<T>();
    println!("-- 23");
    op23::<T>();
    println!("-- 24");
    op24::<T>();
    println!("-- 25");
    op25::<T>();
    println!("-- 26");
    op26::<T>();
    println!("-- 27");
    op27::<T>();
    println!("-- 28");
    op28::<T>();
    println!("-- 29");
    op29::<T>();
    println!("-- 30");
    op30::<T>();
    println!("-- 31");
    op31::<T>();
    println!("-- 32");
    op32::<T>();
    println!("-- 33");
    op33::<T>();
    println!("-- 34");
    op34::<T>();
    println!("-- 35");
    op35::<T>();
    println!("-- 36");
    op36::<T>();
    println!("-- 37");
    op37::<T>();
    println!("-- 38");
    op38::<T>();
    println!("-- 39");
    op39::<T>();
    println!("-- 40");
    op40::<T>();
    println!("-- 41");
    op41::<T>();
    println!("-- 42");
    op42::<T>();
    println!("-- 43");
    op43::<T>();
    println!("-- 44");
    op44::<T>();
    println!("-- 45");
    op45::<T>();
    println!("-- 46");
    op46::<T>();
    println!("-- 47");
    op47::<T>();
    println!("-- 48");
    op48::<T>();
    println!("-- 49");
    op49::<T>();
    println!("-- 50");
    op50::<T>();
    println!("-- 51");
    op51::<T>();
    println!("-- 52");
    op52::<T>();
    println!("-- 53");
    op53::<T>();
    println!("-- 54");
    op54::<T>();
    println!("-- 55");
    op55::<T>();
    println!("-- 56");
    op56::<T>();
    println!("-- 57");
    op57::<T>();
    println!("-- 58");
    op58::<T>();
}
fn main() {
    println!("== Box<dyn Shape>");
    all::<Box<dyn Shape>>();
    println!("== Box<Plain>");
    all::<Box<Plain>>();
    println!("== Own");
    all::<Own>();
    println!("== Pick");
    all::<Pick>();
    println!("== Derived");
    all::<Derived>();
    println!("== Gen<Box<dyn Shape>>");
    all::<Gen<Box<dyn Shape>>>();
    println!("== (Box<dyn Shape>, u8)");
    all::<(Box<dyn Shape>, u8)>();
    println!("== &'static Cell<u32>");
    all::<&'static Cell<u32>>();
    println!("== Gen<&'static Cell<u32>>");
    all::<Gen<&'static Cell<u32>>>();
    println!("== Rc<Cell<u32>>");
    all::<Rc<Cell<u32>>>();
}
