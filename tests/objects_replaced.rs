// What a `&mut Box<dyn Tr>` leads to may be replaced by an object of another type, wherever the Box is.
use std::collections::*;
use std::cell::*;
use std::rc::Rc;
use std::fmt::Debug;
trait Shape { fn n(&self) -> u32; fn grow(&mut self) { } fn into(self: Box<Self>) -> u32 { 0 } }
#[derive(Debug, Clone, PartialEq)] struct A(u32);
struct B { x: u32, y: String }
#[derive(Debug, Clone, PartialEq)] enum E { P, Q(u32) }
impl Shape for A { fn n(&self) -> u32 { self.0 } fn grow(&mut self) { self.0 += 10; } fn into(self: Box<Self>) -> u32 { self.0 } }
impl Shape for B { fn n(&self) -> u32 { self.x + self.y.len() as u32 } fn grow(&mut self) { self.y.push('!'); self.x += 100 } fn into(self: Box<Self>) -> u32 { self.x } }
impl Shape for E { fn n(&self) -> u32 { match self { E::P => 1000, E::Q(n) => *n } } fn grow(&mut self) { *self = match self { E::P => E::Q(1), E::Q(n) => E::Q(*n * 2) } } }
impl Shape for u32 { fn n(&self) -> u32 { *self } fn grow(&mut self) { *self += 1; } }
type S = Box<dyn Shape>;
fn a(n: u32) -> S { Box::new(A(n)) }
fn b(n: u32) -> S { Box::new(B { x: n, y: "abc".to_string() }) }
fn e(n: u32) -> S { if n == 0 { Box::new(E::P) } else { Box::new(E::Q(n)) } }
fn i(n: u32) -> S { Box::new(n) }
fn all(v: &[S]) -> String { v.iter().map(|x| x.n().to_string()).collect::<Vec<_>>().join(" ") }
mod lists {
    use super::*;
    pub fn run() {
        // a list
        let mut v = vec![a(1), b(2), e(3), i(4)];
        for x in &mut v { *x = b(x.n()); } println!("{}", all(&v));
        for (k, x) in v.iter_mut().enumerate() { if k % 2 == 0 { *x = a(7); } x.grow(); } println!("{}", all(&v));
        v[0] = i(5); { let r = &mut v[1]; *r = e(0); r.grow(); r.grow(); } println!("{}", all(&v));
        v.swap(0, 2); v.reverse(); println!("{}", all(&v));
        v.sort_by_key(|x| x.n()); println!("{}", all(&v));
        if let Some(x) = v.get_mut(1) { *x = a(50); } if let Some(x) = v.last_mut() { x.grow(); *x = b(1); x.grow(); } println!("{}", all(&v));
        let (l, r) = v.split_at_mut(2); std::mem::swap(&mut l[0], &mut r[1]); println!("{}", all(&v));
        for c in v.chunks_mut(2) { c[0] = e(9); c.swap(0, 1); } println!("{}", all(&v));
        if let [first, .., last] = &mut v[..] { std::mem::swap(first, last); *first = i(77); first.grow(); } println!("{}", all(&v));
        v.iter_mut().for_each(|x| *x = i(x.n() + 1)); println!("{}", all(&v));
        v.iter_mut().rev().take(2).for_each(|x| { x.grow(); *x = b(x.n()) }); println!("{}", all(&v));
        v.retain_mut(|x| { *x = a(x.n() * 2); x.n() % 4 == 0 }); println!("{}", all(&v));
        v.push(b(3)); v.fill_with(|| e(4)); println!("{}", all(&v));
        let m = v.iter_mut().max_by_key(|x| x.n()).unwrap(); *m = b(100); println!("{}", all(&v));
        let mut d: VecDeque<S> = v.into_iter().collect(); d.push_front(a(1));
        for x in d.iter_mut() { x.grow(); *x = a(x.n()); } *d.front_mut().unwrap() = b(1); *d.back_mut().unwrap() = i(2); d[1] = e(3); d.swap(0, 1); println!("{}", d.iter().map(|x| x.n().to_string()).collect::<Vec<_>>().join(" "));
        let mut arr = [a(1), b(2), i(3)]; for x in arr.iter_mut() { *x = e(x.n()); } arr[1] = a(9); let [p, q, _] = &mut arr; std::mem::swap(p, q); *p = b(0); println!("{}", all(&arr));
        let arr = arr.map(|mut x| { let r = &mut x; *r = i(r.n()); x }); println!("{}", all(&arr));
    }
}
mod fields {
    use super::*;
    struct H { s: S, o: Option<S>, t: (S, u32), v: Vec<S> }
    impl H {
        fn s(&mut self) -> &mut S { &mut self.s }
        fn o(&mut self) -> Option<&mut S> { self.o.as_mut() }
        fn obj(&mut self) -> &mut dyn Shape { &mut *self.s }
        fn obj2(&mut self) -> &mut dyn Shape { self.s.as_mut() }
        fn all(&mut self) -> Vec<&mut S> { let mut v: Vec<&mut S> = self.v.iter_mut().collect(); v.push(&mut self.s); v.push(&mut self.t.0); v }
        fn swap(&mut self) { std::mem::swap(&mut self.s, &mut self.t.0); }
        fn put(&mut self, s: S) -> S { std::mem::replace(&mut self.s, s) }
        fn show(&self) { println!("{} {:?} {} [{}]", self.s.n(), self.o.as_ref().map(|x| x.n()), self.t.0.n(), all(&self.v)); }
    }
    fn grow(x: &mut dyn Shape) { x.grow(); }
    fn growb(x: &mut S) { x.grow(); grow(&mut **x); grow(x.as_mut()); *x = b(x.n()); grow(&mut **x); }
    fn two(x: &mut S, y: &mut S) { std::mem::swap(x, y); growb(x); growb(&mut *y); }
    fn pick<'a>(x: &'a mut S, y: &'a mut S, f: bool) -> &'a mut S { if f { x } else { y } }
    fn rec(x: &mut S, n: u32) { if n > 0 { *x = if n % 2 == 0 { a(x.n() + n) } else { e(x.n() + n) }; rec(x, n - 1); } }
    pub fn run() {
        let mut h = H { s: a(1), o: Some(b(2)), t: (e(3), 4), v: vec![i(5), a(6)] };
        h.show(); *h.s() = b(10); *h.o().unwrap() = i(11); h.show();
        h.obj().grow(); h.obj2().grow(); h.show();
        for x in h.all() { *x = e(x.n() + 1); x.grow(); } h.show();
        h.swap(); println!("{}", h.put(a(9)).n()); h.show();
        if let Some(x) = &mut h.o { *x = a(20); x.grow(); } h.show();
        if let Some(ref mut x) = h.o { *x = e(0); x.grow(); } h.show();
        match &mut h { H { s, t: (t, n), .. } => { *s = b(*n); std::mem::swap(s, t); *n += 1; } } h.show();
        let H { s, o, .. } = &mut h; *s = o.take().unwrap(); *o = Some(i(8)); h.show();
        let old = h.o.replace(b(30)); println!("{}", old.unwrap().n()); *h.o.get_or_insert_with(|| a(1)) = e(5); h.show();
        *h.o.insert(a(3)) = b(4); h.show(); h.o = None; *h.o.get_or_insert_with(|| a(1)) = e(5); h.show();
        let mut x = a(1); let mut y = b(2); two(&mut x, &mut y); println!("{} {}", x.n(), y.n());
        *pick(&mut x, &mut y, true) = i(3); *pick(&mut x, &mut y, false) = e(4); println!("{} {}", x.n(), y.n());
        rec(&mut x, 5); println!("{}", x.n()); { let r = &mut x; let rr = &mut *r; *rr = b(1); let rrr = &mut r.n(); *rrr += 1; r.grow(); } println!("{}", x.n());
        let mut p = (a(1), b(2)); { let (l, r) = (&mut p.0, &mut p.1); std::mem::swap(l, r); *l = i(l.n() + 1); } println!("{} {}", p.0.n(), p.1.n());
        let (ref mut l, _) = p; *l = e(8); println!("{}", p.0.n());
        let mut f = |x: &mut S| { let n = x.n(); *x = b(n); n }; println!("{} {}", f(&mut x), f(&mut y)); println!("{} {}", x.n(), y.n());
        let mut g = || { x = a(x.n()); let r = &mut y; *r = i(1); r.grow(); }; g(); g(); println!("{} {}", x.n(), y.n());
        let mut r = &mut x; *r = b(3); r = &mut y; *r = b(4); println!("{} {}", x.n(), y.n());
        { let rr = &mut &mut x; **rr = i(60); rr.grow(); let z = &mut y; *rr = z; **rr = e(0); } println!("{} {}", x.n(), y.n());
        println!("{} {}", x.into(), y.into());
    }
}
mod generic {
    use super::*;
    fn put<T>(x: &mut T, y: T) -> T { std::mem::replace(x, y) }
    fn put2<T>(x: &mut T, y: T) { *x = y; }
    fn sw<T>(x: &mut T, y: &mut T) { std::mem::swap(x, y); }
    fn each<T, F: FnMut(&mut T)>(v: &mut [T], mut f: F) { for x in v { f(x); } }
    fn first<T>(v: &mut Vec<T>) -> Option<&mut T> { v.first_mut() }
    fn take<T: Default>(x: &mut T) -> T { std::mem::take(x) }
    struct W<T> { t: T }
    impl<T> W<T> { fn g(&mut self) -> &mut T { &mut self.t } fn set(&mut self, t: T) { self.t = t; } fn with<R>(&mut self, f: impl FnOnce(&mut T) -> R) -> R { f(&mut self.t) } }
    impl<T> std::ops::Deref for W<T> { type Target = T; fn deref(&self) -> &T { &self.t } }
    impl<T> std::ops::DerefMut for W<T> { fn deref_mut(&mut self) -> &mut T { &mut self.t } }
    struct L(Vec<S>);
    impl std::ops::Index<usize> for L { type Output = S; fn index(&self, i: usize) -> &S { &self.0[i] } }
    impl std::ops::IndexMut<usize> for L { fn index_mut(&mut self, i: usize) -> &mut S { &mut self.0[i] } }
    impl Default for S { fn default() -> S { i(42) } }
    pub fn run() {
        let mut x = a(1); let mut y = b(2);
        println!("{}", put(&mut x, b(3)).n()); put2(&mut y, e(4)); sw(&mut x, &mut y); println!("{} {}", x.n(), y.n());
        let mut v = vec![a(1), b(2), i(3)]; each(&mut v, |x| { *x = e(x.n() + 1); x.grow(); }); *first(&mut v).unwrap() = b(9); println!("{}", all(&v));
        println!("{} {}", take(&mut x).n(), x.n()); println!("{} {}", std::mem::take(&mut v[1]).n(), all(&v));
        let mut w = W { t: a(1) }; *w.g() = b(2); println!("{}", w.t.n()); w.set(i(3)); w.g().grow(); println!("{}", w.t.n()); w.with(|x| *x = e(0)); w.with(|x| x.grow()); println!("{}", w.t.n());
        *w = b(5); w.grow(); println!("{}", w.n()); sw(&mut *w, &mut x); println!("{} {}", w.n(), x.n()); { let r: &mut S = &mut w; *r = a(3); } println!("{}", w.n());
        let mut l = L(v); l[0] = i(1); l[1].grow(); { let r = &mut l[2]; *r = b(r.n()); r.grow(); } println!("{}", all(&l.0)); std::mem::swap(&mut l[0], &mut x); println!("{}", all(&l.0));
        let mut m: HashMap<u32, S> = HashMap::new(); m.insert(1, a(1)); *m.entry(1).or_insert_with(|| b(1)) = b(2); *m.entry(2).or_insert_with(|| a(1)) = e(6); if let Some(x) = m.get_mut(&1) { x.grow(); *x = i(x.n()); x.grow(); } println!("{} {}", m[&1].n(), m[&2].n());
        for x in m.values_mut() { *x = a(x.n() + 1); } for (k, x) in &mut m { *x = b(*k); } for (k, x) in m.iter_mut() { *x = e(x.n() + *k); } println!("{} {}", m[&1].n(), m[&2].n());
        m.entry(1).and_modify(|x| *x = b(70)).or_insert_with(|| a(1)); println!("{}", m[&1].n()); let old = m.insert(1, i(5)); println!("{} {}", old.unwrap().n(), m[&1].n());
        let mut t: BTreeMap<u32, S> = BTreeMap::new(); t.insert(1, a(1)); t.insert(2, b(1)); for (_, x) in t.range_mut(1..) { *x = e(x.n()); } *t.get_mut(&2).unwrap() = i(6); *t.entry(3).or_insert_with(|| a(1)) = b(6); if let Some(mut o) = t.first_entry() { *o.get_mut() = b(8); } println!("{:?}", t.values().map(|x| x.n()).collect::<Vec<_>>());
        let c = RefCell::new(a(1)); *c.borrow_mut() = b(2); c.borrow_mut().grow(); { let mut g = c.borrow_mut(); *g = e(3); let r = &mut *g; r.grow(); *r = i(r.n()); r.grow(); } println!("{}", c.borrow().n()); println!("{} {}", c.replace(a(5)).n(), c.borrow().n());
        let c2 = RefCell::new(b(8)); c.swap(&c2); println!("{} {}", c.borrow().n(), c2.borrow().n()); sw(&mut *c.borrow_mut(), &mut *c2.borrow_mut()); println!("{} {}", c.borrow().n(), c2.borrow().n()); let mut c = c; *c.get_mut() = i(3); println!("{}", c.into_inner().n());
        let k = Cell::new(a(4)); let o = k.replace(b(5)); println!("{} {}", o.n(), k.into_inner().n());
        let rc = Rc::new(RefCell::new(a(1))); let rd = rc.clone(); *rc.borrow_mut() = b(1); println!("{}", rd.borrow().n()); { let mut m = RefMut::map(rc.borrow_mut(), |x| x); *m = e(4); m.grow(); } println!("{}", rd.borrow().n());
        let mu = std::sync::Mutex::new(a(1)); *mu.lock().unwrap() = b(2); { let mut g = mu.lock().unwrap(); g.grow(); *g = i(g.n()); sw(&mut *g, &mut x); } println!("{} {}", mu.lock().unwrap().n(), x.n());
        let mut rc = Rc::new(a(1)); *Rc::get_mut(&mut rc).unwrap() = b(4); println!("{}", rc.n());
        let mut bb: Box<S> = Box::new(a(1)); *bb = b(7); bb.grow(); { let r = &mut bb; **r = i(1); r.grow(); *r = Box::new(e(3)); let s: &mut S = r; *s = a(s.n()); } println!("{}", bb.n());
    }
}
mod kinds {
    use super::*;
    use std::any::Any; use std::error::Error;
    fn setf(f: &mut Box<dyn Fn(u32) -> u32>, n: u32) { *f = Box::new(move |x| x + n); }
    fn wrapf(f: &mut Box<dyn Fn(u32) -> u32>) { let old = std::mem::replace(f, Box::new(|x| x)); *f = Box::new(move |x| old(old(x))); }
    #[derive(Debug)] struct Er(u32); impl std::fmt::Display for Er { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "er{}", self.0) } } impl Error for Er {}
    #[derive(Debug)] struct Es { s: String } impl std::fmt::Display for Es { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "es{}", self.s) } } impl Error for Es {}
    fn sete(x: &mut Box<dyn Error>) { let s = x.to_string(); *x = if s.len() < 4 { Box::new(Es { s }) } else { s.into() }; }
    fn seta(x: &mut Box<dyn Any>) { if let Some(n) = x.downcast_mut::<u32>() { *n += 1; if *n > 3 { *x = Box::new("s".to_string()); } } else if let Some(s) = x.downcast_mut::<String>() { s.push('x'); if s.len() > 2 { *x = Box::new(A(7)); } } else { println!("{:?}", x.downcast_ref::<A>()); *x = Box::new(1u32); } }
    fn seti(x: &mut Box<dyn Iterator<Item = u32>>) { println!("{:?}", x.next()); let old = std::mem::replace(x, Box::new(std::iter::empty())); *x = Box::new(old.map(|n| n * 2)); }
    fn setd(x: &mut Box<dyn Debug>) { let s = format!("{:?}", x); *x = if s.len() % 2 == 0 { Box::new(A(s.len() as u32)) } else { Box::new(s) }; }
    fn rcd(x: &mut Rc<dyn Shape>) { *x = Rc::new(B { x: x.n(), y: "q".into() }); }
    fn refd<'a>(x: &mut &'a dyn Shape, y: &'a dyn Shape) { *x = y; }
    fn mutd<'a>(x: &mut &'a mut dyn Shape, y: &'a mut dyn Shape) { x.grow(); *x = y; x.grow(); }
    fn sl(x: &mut Box<[u32]>) { *x = vec![x.len() as u32; 3].into(); x[0] = 9; }
    fn st(x: &mut Box<str>) { *x = format!("{}{}", x, x).into(); }
    struct Tail<T: ?Sized> { n: u32, t: T }
    fn tail(x: &mut Box<Tail<dyn Shape>>) { x.n += 1; x.t.grow(); *x = Box::new(Tail { n: x.n, t: B { x: x.t.n(), y: "zz".into() } }); }
    pub fn run() {
        let mut f: Box<dyn Fn(u32) -> u32> = Box::new(|x| x * 2); println!("{}", f(1)); wrapf(&mut f); println!("{}", f(1)); setf(&mut f, 5); println!("{}", f(1)); wrapf(&mut f); println!("{}", f(1));
        let mut v = vec![f, Box::new(|x| x)]; for f in &mut v { wrapf(f); } setf(&mut v[1], 9); v.swap(0, 1); println!("{} {}", v[0](1), v[1](1));
        let mut m: Box<dyn FnMut() -> u32> = Box::new(|| 1); { let r = &mut m; println!("{}", r()); let mut n = 0; *r = Box::new(move || { n += 1; n }); println!("{} {}", r(), (*r)()); } println!("{}", m());
        let mut x: Box<dyn Error> = Box::new(Er(3)); sete(&mut x); println!("{} {:?}", x, x); sete(&mut x); println!("{} {:?}", x, x);
        let mut x: Box<dyn Any> = Box::new(2u32); for _ in 0..8 { seta(&mut x); println!("{:?} {:?} {:?}", x.downcast_ref::<u32>(), x.downcast_ref::<String>(), x.is::<A>()); }
        let mut x: Box<dyn Iterator<Item = u32>> = Box::new(1..); seti(&mut x); seti(&mut x); println!("{:?}", x.by_ref().take(3).collect::<Vec<_>>());
        let mut x: Box<dyn Debug> = Box::new(3); setd(&mut x); println!("{:?}", x); setd(&mut x); println!("{:?}", x);
        let mut x: Rc<dyn Shape> = Rc::new(A(1)); rcd(&mut x); println!("{}", x.n());
        let (p, q) = (A(1), B { x: 1, y: "abcd".into() }); let mut x: &dyn Shape = &p; refd(&mut x, &q); println!("{}", x.n());
        let (mut p, mut q) = (A(1), B { x: 1, y: "abcd".into() }); { let mut x: &mut dyn Shape = &mut p; mutd(&mut x, &mut q); println!("{}", x.n()); } println!("{} {}", p.n(), q.n());
        let mut x: Box<[u32]> = Box::new([1, 2]); sl(&mut x); println!("{:?}", x); let mut x: Box<str> = "ab".into(); st(&mut x); st(&mut x); println!("{}", x);
        let mut x: Box<Tail<dyn Shape>> = Box::new(Tail { n: 1, t: A(5) }); tail(&mut x); println!("{} {}", x.n, x.t.n()); tail(&mut x); println!("{} {}", x.n, x.t.n());
    }
}
mod states {
    use super::*;
    use std::pin::Pin; use std::future::Future; use std::task::*;
    trait State { fn next(self: Box<Self>, s: &str) -> Box<dyn State>; fn name(&self) -> String; }
    struct Start; struct Mid { s: String } struct End(u32, u32);
    impl State for Start { fn next(self: Box<Self>, s: &str) -> Box<dyn State> { Box::new(Mid { s: s.into() }) } fn name(&self) -> String { "start".into() } }
    impl State for Mid { fn next(self: Box<Self>, s: &str) -> Box<dyn State> { if s == "end" { Box::new(End(self.s.len() as u32, 3)) } else { Box::new(Mid { s: self.s + s }) } } fn name(&self) -> String { format!("mid {}", self.s) } }
    impl State for End { fn next(self: Box<Self>, _: &str) -> Box<dyn State> { self } fn name(&self) -> String { format!("end {} {}", self.0, self.1) } }
    fn step(s: &mut Box<dyn State>, w: &str) { let old = std::mem::replace(s, Box::new(Start)); *s = old.next(w); }
    fn stepo(s: &mut Option<Box<dyn State>>, w: &str) { if let Some(x) = s.take() { *s = Some(x.next(w)); } }
    struct Node { v: S, next: Option<Box<Node>> }
    trait Vis { fn see(&mut self, x: &mut S); }
    struct Up(u32); impl Vis for Up { fn see(&mut self, x: &mut S) { self.0 += x.n(); if x.n() > 2 { *x = b(self.0); } } }
    fn walk(n: &mut Node, v: &mut dyn Vis) { v.see(&mut n.v); if let Some(m) = &mut n.next { walk(m, v); } }
    trait Own { fn own(&mut self, n: u32); fn me(&mut self) -> &mut Self; }
    impl Own for S { fn own(&mut self, n: u32) { let k = self.n(); *self = if n == 0 { a(k) } else { b(k + n) }; self.grow(); } fn me(&mut self) -> &mut Self { self } }
    fn gnr<T: Own>(x: &mut T) { x.own(3); x.me().own(0); x.me().me().own(1); }
    async fn five() -> u32 { 5 } async fn six(n: u32) -> u32 { five().await + n }
    fn setfut(p: &mut Pin<Box<dyn Future<Output = u32>>>) { *p = Box::pin(six(1)); }
    struct Nw; impl Wake for Nw { fn wake(self: std::sync::Arc<Self>) {} }
    struct D(&'static str); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } } impl Shape for D { fn n(&self) -> u32 { self.0.len() as u32 } }
    struct D2(u32, A); impl Drop for D2 { fn drop(&mut self) { println!("drop2 {}", self.0); } } impl Shape for D2 { fn n(&self) -> u32 { self.0 + self.1.0 } }
    fn dset(x: &mut S, y: S) { println!("set"); *x = y; println!("done"); }
    pub fn run() {
        let mut s: Box<dyn State> = Box::new(Start); for w in ["ab", "cd", "end", "x"] { step(&mut s, w); println!("{}", s.name()); }
        let mut s: Option<Box<dyn State>> = Some(Box::new(Start)); for w in ["ab", "cd", "end", "x"] { stepo(&mut s, w); println!("{}", s.as_ref().unwrap().name()); }
        let mut n = Node { v: a(2), next: Some(Box::new(Node { v: i(3), next: Some(Box::new(Node { v: e(4), next: None })) })) }; let mut u = Up(0); walk(&mut n, &mut u); walk(&mut n, &mut u); println!("{} {}", u.0, n.next.as_ref().unwrap().v.n());
        { let mut c = &mut n; while c.next.is_some() { c = c.next.as_mut().unwrap(); } c.v = i(1); let r = &mut c.v; *r = b(5); } println!("{}", n.next.unwrap().next.unwrap().v.n());
        let mut x = a(1); x.own(2); println!("{}", x.n()); gnr(&mut x); println!("{}", x.n()); let mut v = vec![x, i(1)]; for x in &mut v { x.own(0); gnr(x); } println!("{}", all(&v));
        let w: Waker = std::sync::Arc::new(Nw).into(); let mut cx = Context::from_waker(&w); let mut p: Pin<Box<dyn Future<Output = u32>>> = Box::pin(five()); println!("{:?}", p.as_mut().poll(&mut cx)); setfut(&mut p); println!("{:?}", p.as_mut().poll(&mut cx)); p.set_it(&mut cx);
        let mut x: S = Box::new(D("one")); dset(&mut x, Box::new(D2(1, A(2)))); println!("{}", x.n()); dset(&mut x, a(1)); dset(&mut x, Box::new(D("two"))); { let r = &mut x; let o = std::mem::replace(r, Box::new(D2(3, A(4)))); println!("{}", o.n()); } let mut v = vec![x]; for x in v.iter_mut() { *x = Box::new(D("three")); } println!("end");
    }
    trait SetIt { fn set_it(&mut self, cx: &mut Context); } impl SetIt for Pin<Box<dyn Future<Output = u32>>> { fn set_it(&mut self, cx: &mut Context) { *self = Box::pin(async { 77 }); println!("{:?}", self.as_mut().poll(cx)); } }
}
mod patterns {
    use super::*;
    pub fn run() {
        let mut x = a(1); x.grow(); println!("{}", x.n()); let mut v = vec![a(1), b(2)]; v[1].grow(); v[0] = b(3); v[0].grow(); println!("{}", all(&v));
        let mut bb: Box<S> = Box::new(a(1)); { let r: &mut S = bb.as_mut(); *r = b(1); r.grow(); } println!("{}", bb.n()); { let r: &mut dyn Shape = bb.as_mut().as_mut(); r.grow(); } println!("{}", bb.n()); { use std::ops::DerefMut; let r: &mut S = bb.deref_mut(); *r = e(4); let o: &mut dyn Shape = r.deref_mut(); o.grow(); } println!("{}", bb.n());
        let mut o: Option<Box<S>> = Some(Box::new(a(1))); if let Some(x) = o.as_deref_mut() { *x = b(4); x.grow(); } println!("{}", o.as_ref().unwrap().n()); if let Some(x) = o.as_mut() { **x = e(4); x.grow(); *x = Box::new(i(x.n())); } println!("{}", o.unwrap().n());
        let mut o: Option<S> = Some(a(1)); if let Some(x) = o.as_deref_mut() { x.grow(); } if let Some(x) = o.as_mut() { x.grow(); *x = b(x.n()); x.grow(); } println!("{}", o.as_deref().unwrap().n()); while let Some(x) = &mut o { if x.n() > 5 { *x = i(1); } else { x.grow(); if x.n() == 4 { o = None; } } } println!("{}", o.is_none());
        if let Some(x) = o.get_or_insert_with(|| a(1)).n().checked_sub(1) { println!("{}", x); } if let Some(ref mut s) = o { let t = std::mem::replace(s, e(0)); println!("{} {}", t.n(), s.n()); }
        let mut r: Result<S, S> = Ok(a(1)); if let Ok(x) = &mut r { *x = b(1); } if let Ok(x) = r.as_mut() { x.grow(); *x = i(x.n()); } match r { Ok(ref mut x) | Err(ref mut x) => { x.grow(); *x = e(x.n()); } } println!("{}", r.as_ref().ok().unwrap().n()); r = Err(a(2)); match &mut r { Ok(x) | Err(x) => std::mem::swap(x, &mut v[0]) } println!("{} {}", r.err().unwrap().n(), v[0].n());
        let mut h: BinaryHeap<u32> = BinaryHeap::new(); h.push(1);
        let mut l: LinkedList<S> = LinkedList::new(); l.push_back(a(1)); l.push_back(b(2)); for x in l.iter_mut() { *x = i(x.n()); x.grow(); } *l.front_mut().unwrap() = b(1); println!("{:?}", l.iter().map(|x| x.n()).collect::<Vec<_>>());
        let mut vv = vec![vec![a(1), b(2)], vec![i(3)]]; for r in &mut vv { for x in r { let n = x.n(); *x = e(n + 1); } } vv[0][1].grow(); let (p, q) = vv.split_at_mut(1); std::mem::swap(&mut p[0][0], &mut q[0][0]); std::mem::swap(&mut vv[0], &mut Vec::new()); println!("{} {}", vv[0].len(), all(&vv[1]));
        let mut m = [[a(1), b(2)], [i(3), e(0)]]; m[0][0] = i(9); let r = &mut m[1][1]; *r = b(r.n()); m[1].swap(0, 1); println!("{} {}", all(&m[0]), all(&m[1])); let [[x, _], [_, y]] = &mut m; std::mem::swap(x, y); println!("{} {}", all(&m[0]), all(&m[1]));
        let mut t = ((a(1), 2), b(3)); { let ((x, n), y) = &mut t; *n += 1; std::mem::swap(x, y); *x = i(*n); } println!("{} {} {}", t.0.0.n(), t.0.1, t.1.n()); for (k, (x, n)) in vec![(a(1), 2), (b(3), 4)].iter_mut().enumerate() { *x = i(*n + k as u32); x.grow(); println!("{}", x.n()); }
        let mut s = vec![Some(a(1)), None, Some(b(1))]; for x in s.iter_mut().flatten() { *x = i(5); } for x in s.iter_mut().filter_map(|x| x.as_mut()) { x.grow(); *x = b(x.n()); } println!("{:?}", s.iter().map(|x| x.as_ref().map(|x| x.n())).collect::<Vec<_>>());
        let mut it = v.iter_mut(); let p = it.next().unwrap(); let q = it.next().unwrap(); std::mem::swap(p, q); *p = b(p.n()); println!("{}", all(&v)); let mut ps: Vec<(usize, &mut S)> = v.iter_mut().enumerate().collect(); ps.reverse(); for (k, x) in ps { *x = a(k as u32); } println!("{}", all(&v));
        let mut x2 = a(3); let x2 = &mut x2; let mut z = v.iter_mut().zip(vec![b(5), e(6)]); while let Some((x, y)) = z.next() { *x = y; } println!("{}", all(&v)); for w in v.iter_mut().skip(1).step_by(2).chain([&mut *x2].into_iter()) { *w = i(8); } println!("{} {}", all(&v), x2.n());
        v.extend([a(4), b(5), e(6)]); for w in v.chunks_exact_mut(2) { let (l, r) = w.split_at_mut(1); std::mem::swap(&mut l[0], &mut r[0]); } println!("{}", all(&v)); v.rotate_left(2); v.sort_by(|a, b| b.n().cmp(&a.n())); v.dedup_by_key(|x| x.n()); v.insert(1, b(9)); let r = v.swap_remove(0); println!("{} {}", r.n(), all(&v)); let x = v.pop().unwrap(); v.truncate(2); println!("{} {}", x.n(), all(&v)); { let mut d = v.drain(..); while let Some(mut x) = d.next() { let r = &mut x; *r = b(r.n()); println!("{}", x.n()); } } println!("{}", v.len());
    }
}
mod handed_on {
    use super::*;
    use std::any::Any;
    trait Ev { fn go(&mut self, h: &mut Hub); fn id(&self) -> u32; fn boxed(&self) -> Box<dyn Ev>; }
    #[derive(Clone)] struct E1(u32); #[derive(Clone)] struct E2 { a: String }
    impl Ev for E1 { fn go(&mut self, h: &mut Hub) { self.0 += 1; h.evs.push(self.boxed()); } fn id(&self) -> u32 { self.0 } fn boxed(&self) -> Box<dyn Ev> { Box::new(self.clone()) } }
    impl Ev for E2 { fn go(&mut self, h: &mut Hub) { self.a.push('z'); if let Some(x) = h.evs.last_mut() { *x = self.boxed(); } } fn id(&self) -> u32 { self.a.len() as u32 } fn boxed(&self) -> Box<dyn Ev> { Box::new(self.clone()) } }
    struct Hub { evs: Vec<Box<dyn Ev>> }
    impl Hub { fn run(&mut self) { for k in 0..self.evs.len() { let mut x = std::mem::replace(&mut self.evs[k], Box::new(E1(0))); x.go(self); self.evs[k] = x; } } fn at(&mut self, k: usize) -> Option<&mut Box<dyn Ev>> { self.evs.get_mut(k) } fn find(&mut self, id: u32) -> Option<&mut Box<dyn Ev>> { self.evs.iter_mut().find(|e| e.id() == id) } }
    impl Clone for Box<dyn Ev> { fn clone(&self) -> Self { self.boxed() } }
    #[derive(Clone)] struct Deep { x: Box<dyn Ev>, y: Vec<Box<dyn Ev>> }
    struct Tree { kids: Vec<Tree>, v: Box<dyn Any> }
    impl Tree { fn each(&mut self, f: &mut dyn FnMut(&mut Box<dyn Any>)) { f(&mut self.v); for k in &mut self.kids { k.each(f); } } }
    fn apply(fs: &mut [Box<dyn FnMut(&mut S)>], x: &mut S) { for f in fs.iter_mut() { f(x); } }
    fn mk(n: u32) -> impl FnMut(&mut S) { move |x| { *x = if x.n() % 2 == n % 2 { b(n) } else { i(x.n() + n) }; } }
    struct It<'a> { v: std::slice::IterMut<'a, S> } impl<'a> Iterator for It<'a> { type Item = &'a mut S; fn next(&mut self) -> Option<&'a mut S> { self.v.next() } }
    struct Ref2<'a> { r: &'a mut S, o: Option<&'a mut S> } impl<'a> Ref2<'a> { fn go(&mut self) { *self.r = b(self.r.n()); if let Some(o) = &mut self.o { std::mem::swap(*o, self.r); } if let Some(o) = self.o.as_mut() { **o = e(o.n()); o.grow(); } if let Some(o) = self.o.take() { *o = i(o.n()); } } }
    macro_rules! set { ($x:expr, $y:expr) => { *$x = $y; } }
    enum Slot { Full(S), Pair(S, S), Empty } impl Slot { fn top(&mut self) -> Option<&mut S> { match self { Slot::Full(x) | Slot::Pair(x, _) => Some(x), Slot::Empty => None } } fn flip(&mut self) { if let Slot::Pair(x, y) = self { std::mem::swap(x, y); } *self = match std::mem::replace(self, Slot::Empty) { Slot::Full(x) => Slot::Pair(x, a(1)), Slot::Pair(x, y) => if x.n() > y.n() { Slot::Full(x) } else { Slot::Full(y) }, Slot::Empty => Slot::Full(e(0)) }; } fn ns(&self) -> String { match self { Slot::Full(x) => format!("F{}", x.n()), Slot::Pair(x, y) => format!("P{},{}", x.n(), y.n()), Slot::Empty => "-".into() } } }
    fn ret(x: &mut S) -> Result<&mut S, String> { if x.n() == 0 { return Err("zero".into()); } *x = b(x.n()); Ok(x) }
    fn chain(x: &mut S) -> Result<u32, String> { let y = ret(x)?; *y = i(y.n()); let z = ret(y)?; z.grow(); Ok(z.n()) }
    pub fn run() {
        let mut h = Hub { evs: vec![Box::new(E1(1)), Box::new(E2 { a: "q".into() }), Box::new(E1(5))] }; h.run(); h.run(); println!("{:?}", h.evs.iter().map(|e| e.id()).collect::<Vec<_>>());
        if let Some(e) = h.at(0) { *e = Box::new(E2 { a: "qwertyuiop".into() }); } if let Some(e) = h.find(10) { let old = e.clone(); *e = Box::new(E1(old.id() * 2)); } println!("{:?}", h.evs.iter().map(|e| e.id()).collect::<Vec<_>>());
        let d = Deep { x: Box::new(E1(1)), y: h.evs.clone() }; let mut d2 = d.clone(); *(&mut d2.x) = Box::new(E2 { a: "a".repeat(9) }); for e in d2.y.iter_mut().take(1) { *e = d.x.clone(); } println!("{} {} {} {}", d.x.id(), d2.x.id(), d.y[0].id(), d2.y[0].id()); let mut d3 = d.clone(); d3.clone_from(&d2); println!("{} {}", d3.x.id(), d3.y[0].id()); let mut q = d.x.clone(); q.clone_from(&d2.x); println!("{} {}", q.id(), d2.x.id()); { let r = &mut q; r.clone_from(&d.y[0]); *r = r.clone(); } println!("{}", q.id());
        let mut t = Tree { v: Box::new(1u32), kids: vec![Tree { v: Box::new("x"), kids: vec![] }, Tree { v: Box::new(vec![1u8]), kids: vec![Tree { v: Box::new(2u32), kids: vec![] }] }] }; let mut n = 0; for _ in 0..2 { t.each(&mut |x| { n += 1; if let Some(k) = x.downcast_ref::<u32>() { let k = *k; *x = Box::new(k.to_string()); } else if let Some(s) = x.downcast_mut::<String>() { s.push('!'); } else if x.is::<&str>() { *x = Box::new(vec![7u8]); } else { *x = Box::new(9u32); } }); } println!("{} {:?} {:?} {:?} {:?}", n, t.v.downcast_ref::<String>(), t.kids[0].v.downcast_ref::<u32>(), t.kids[1].v.downcast_ref::<String>(), t.kids[1].kids[0].v.downcast_ref::<String>());
        let mut x = a(1); apply(&mut [Box::new(mk(1)), Box::new(mk(2)), Box::new(|x| x.grow())], &mut x); println!("{}", x.n()); let mut fs: Vec<Box<dyn FnMut(&mut S)>> = vec![Box::new(mk(4))]; fs.push(Box::new(|x| *x = e(1))); apply(&mut fs, &mut x); println!("{}", x.n());
        let mut v = vec![a(1), b(2), e(3)]; for x in (It { v: v.iter_mut() }) { *x = i(x.n()); x.grow(); } println!("{}", all(&v)); let mut y = b(9); { let mut r = Ref2 { r: &mut x, o: Some(&mut y) }; r.go(); r.go(); } println!("{} {}", x.n(), y.n()); set!(&mut x, a(5)); set!(&mut v[1], b(5)); println!("{} {}", x.n(), all(&v));
        let mut s = Slot::Empty; for k in 0..6 { if let Some(x) = s.top() { *x = if k % 2 == 0 { b(k) } else { i(k * 100) }; x.grow(); } println!("{}", s.ns()); s.flip(); } println!("{}", s.ns());
        println!("{:?} {}", chain(&mut x), x.n()); let mut z = i(0); println!("{:?} {}", chain(&mut z), z.n()); let c = |x: &mut S| -> u32 { *x = b(1); x.n() }; println!("{}", [1, 2].iter().map(|_| c(&mut z)).sum::<u32>()); let g: fn(&mut S) = |x| *x = a(3); g(&mut z); println!("{}", z.n());
        let r: &'static mut S = Box::leak(Box::new(a(1))); *r = b(1); r.grow(); println!("{}", r.n()); let (mut p, mut q); p = a(1); q = b(1); (p, q) = (q, p); { let (x, y) = (&mut p, &mut q); (*x, *y) = (i(1), e(0)); } println!("{} {}", p.n(), q.n()); let mut lz = Vec::new(); lz.resize_with(3, || a(2)); lz.iter_mut().fold(0, |k, x| { *x = i(k); k + 1 }); println!("{}", all(&lz)); let any = lz.iter_mut().any(|x| { *x = b(0); x.n() == 3 }); println!("{} {}", any, all(&lz)); let ps = lz.iter_mut().position(|x| { x.grow(); x.n() > 3 }); println!("{:?}", ps); lz.iter_mut().map(|x| { *x = e(2); x }).for_each(|x| x.grow()); println!("{}", all(&lz)); let (l, r): (Vec<&mut S>, Vec<&mut S>) = lz.iter_mut().partition(|x| x.n() > 100); println!("{} {}", l.len(), r.len()); for x in r { *x = b(7); } println!("{}", all(&lz)); let w = std::cell::RefCell::new(lz); w.borrow_mut()[0] = i(1); for x in w.borrow_mut().iter_mut() { *x = a(x.n()); } if let Some(x) = w.borrow_mut().first_mut() { *x = e(0); } println!("{}", all(&w.borrow()));
    }
}
mod leaked {
    trait Q { fn n(&self) -> u32; } impl Q for u32 { fn n(&self) -> u32 { *self } } struct Z { a: u32, b: u32 } impl Q for Z { fn n(&self) -> u32 { self.a + self.b } }
    pub fn run() { let r: &'static mut Box<dyn Q> = Box::leak(Box::new(Box::new(Z { a: 1, b: 2 }))); println!("{}", r.n()); *r = Box::new(7u32); println!("{}", r.n()); *r = Box::new(Z { a: 1, b: 2 }); println!("{}", r.n()); let r2: &'static mut Vec<Box<dyn Q>> = Box::leak(Box::new(vec![])); r2.push(Box::new(1u32)); r2[0] = Box::new(Z { a: 5, b: 6 }); println!("{}", r2[0].n()); }
}
mod cloned_from {
    trait P { fn n(&self) -> String; fn d(&self) -> Box<dyn P>; }
    #[derive(Clone)] struct A(u32); struct B { s: String }
    impl P for A { fn n(&self) -> String { format!("A{}", self.0) } fn d(&self) -> Box<dyn P> { Box::new(A(self.0)) } }
    impl P for B { fn n(&self) -> String { format!("B{}", self.s) } fn d(&self) -> Box<dyn P> { Box::new(B { s: self.s.clone() }) } }
    impl Clone for Box<dyn P> { fn clone(&self) -> Self { println!("clone {}", self.n()); self.d() } fn clone_from(&mut self, o: &Self) { println!("from {} {}", self.n(), o.n()); *self = o.d(); } }
    fn a(n: u32) -> Box<dyn P> { Box::new(A(n)) } fn b(n: u32) -> Box<dyn P> { Box::new(B { s: n.to_string() }) }
    fn cf<T: Clone>(x: &mut T, y: &T) { x.clone_from(y); }
    #[derive(Clone)] struct H { x: Box<dyn P>, v: Vec<Box<dyn P>> }
    fn show(v: &[Box<dyn P>]) { println!("{}", v.iter().map(|x| x.n()).collect::<Vec<_>>().join(" ")); }
    pub fn run() {
        let (mut x, y) = (a(1), b(2)); x.clone_from(&y); println!("{}", x.n()); Clone::clone_from(&mut x, &a(3)); println!("{}", x.n()); cf(&mut x, &y); println!("{}", x.n());
        let mut h = H { x: a(1), v: vec![a(2)] }; let k = H { x: b(1), v: vec![b(2), b(3)] }; h.clone_from(&k); println!("{}", h.x.n()); show(&h.v);
        let mut bb = Box::new(a(1)); bb.clone_from(&Box::new(b(5))); println!("{}", bb.n());
    }
}
fn main() {
    println!("-- lists");
    lists::run();
    println!("-- fields");
    fields::run();
    println!("-- generic");
    generic::run();
    println!("-- kinds");
    kinds::run();
    println!("-- states");
    states::run();
    println!("-- patterns");
    patterns::run();
    println!("-- handed_on");
    handed_on::run();
    println!("-- leaked");
    leaked::run();
    println!("-- cloned_from");
    cloned_from::run();
}
