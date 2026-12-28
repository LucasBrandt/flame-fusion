use std::cell::{Cell, Ref, RefCell};
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;
use std::sync::{Arc, Mutex};
#[derive(Clone)]
struct D(String, Rc<RefCell<Vec<String>>>);
impl Drop for D {
    fn drop(&mut self) {
        self.1.borrow_mut().push(format!("-{}", self.0));
    }
}
struct Log(Rc<RefCell<Vec<String>>>);
impl Log {
    fn d(&self, s: &str) -> D {
        self.0.borrow_mut().push(format!("+{s}"));
        D(s.to_string(), self.0.clone())
    }
    fn flush(&self, t: &str) {
        println!(
            "{t}: {}",
            self.0.borrow_mut().drain(..).collect::<Vec<_>>().join(" ")
        );
    }
}
struct Holder {
    list: Vec<D>,
    opt: Option<D>,
    pair: (D, i32),
}
impl Holder {
    fn take_list(self) -> Vec<D> {
        self.list
    }
    fn swap_opt(&mut self, d: D) -> Option<D> {
        std::mem::replace(&mut self.opt, Some(d))
    }
}
enum Msg {
    One(D),
    Many(Vec<D>),
    Nested(Box<Msg>),
}
fn unwrap_msg(m: Msg) -> Vec<D> {
    match m {
        Msg::One(d) => vec![d],
        Msg::Many(v) => v,
        Msg::Nested(b) => unwrap_msg(*b),
    }
}
fn choose(a: D, b: D, first: bool) -> D {
    if first {
        a
    } else {
        b
    }
}
fn question(l: &Log, fail: bool) -> Result<D, D> {
    let _guard = l.d("g");
    let r: Result<D, D> = if fail { Err(l.d("err")) } else { Ok(l.d("ok")) };
    let d = r?;
    l.d("temp");
    Ok(d)
}
fn looped(l: &Log) -> Option<D> {
    for i in 0..5 {
        let d = l.d(&format!("i{i}"));
        if i == 1 {
            continue;
        }
        if i == 2 {
            return Some(d);
        }
    }
    None
}
struct Guarded<'a> {
    name: &'a str,
    depth: &'a Cell<i32>,
}
impl<'a> Guarded<'a> {
    fn new(name: &'a str, depth: &'a Cell<i32>) -> Self {
        depth.set(depth.get() + 1);
        println!("{}enter {}", "  ".repeat(depth.get() as usize), name);
        Guarded { name, depth }
    }
}
impl Drop for Guarded<'_> {
    fn drop(&mut self) {
        println!("{}leave {}", "  ".repeat(self.depth.get() as usize), self.name);
        self.depth.set(self.depth.get() - 1);
    }
}
fn fact(n: i32, depth: &Cell<i32>) -> i32 {
    let _g = Guarded::new("fact", depth);
    if n <= 1 {
        1
    } else {
        n * fact(n - 1, depth)
    }
}
struct Pool {
    free: RefCell<Vec<u32>>,
}
struct Lease<'a> {
    id: u32,
    pool: &'a Pool,
}
impl Pool {
    fn get(&self) -> Option<Lease<'_>> {
        let id = self.free.borrow_mut().pop()?;
        Some(Lease { id, pool: self })
    }
    fn count(&self) -> usize {
        self.free.borrow().len()
    }
}
impl Drop for Lease<'_> {
    fn drop(&mut self) {
        self.pool.free.borrow_mut().push(self.id);
    }
}
fn first_word(c: &RefCell<String>) -> Ref<'_, str> {
    Ref::map(c.borrow(), |s| s.split(' ').next().unwrap())
}
fn main() {
    let l = Log(Rc::new(RefCell::new(vec![])));
    {
        let h = Holder {
            list: vec![l.d("a"), l.d("b")],
            opt: Some(l.d("c")),
            pair: (l.d("e"), 1),
        };
        let v = h.take_list();
        l.flush("take_list");
        drop(v);
    }
    l.flush("holder");
    {
        let mut h = Holder {
            list: vec![],
            opt: None,
            pair: (l.d("p"), 2),
        };
        h.swap_opt(l.d("s1"));
        let old = h.swap_opt(l.d("s2"));
        println!("{}", old.is_some());
        h.pair.0 = l.d("p2");
        l.flush("swap");
        let (d, n) = h.pair;
        println!("{} {}", d.0, n);
    }
    l.flush("holder2");
    {
        let v = unwrap_msg(Msg::Nested(Box::new(Msg::Many(vec![l.d("m1"), l.d("m2")]))));
        l.flush("msg");
        let _x = &v[0];
    }
    {
        let _ = unwrap_msg(Msg::One(l.d("m3")));
    }
    l.flush("msg2");
    {
        let d = choose(l.d("x"), l.d("y"), false);
        l.flush("choose");
        println!("{}", d.0);
    }
    l.flush("chose");
    println!("{}", question(&l, true).is_err());
    l.flush("q1");
    if let Ok(d) = question(&l, false) {
        println!("{}", d.0);
        l.flush("q2");
    }
    l.flush("q3");
    looped(&l);
    l.flush("loop");
    {
        let mut m = BTreeMap::new();
        m.insert(2, l.d("two"));
        m.insert(1, l.d("one"));
        let e = m.entry(1).or_insert(l.d("unused"));
        println!("{}", e.0);
        l.flush("map");
        m.retain(|k, _| *k > 1);
        l.flush("retain");
        let mut q: VecDeque<D> = m.into_values().collect();
        q.push_front(l.d("zero"));
        while let Some(d) = q.pop_front() {
            if d.0 == "two" {
                l.flush("mid");
            }
        }
    }
    l.flush("queue");
    {
        let v: Vec<D> = ["1", "2", "3", "4"]
            .iter()
            .map(|s| l.d(s))
            .filter(|d| d.0 != "2")
            .take(2)
            .collect();
        l.flush("iter");
        let c = v.clone();
        drop(v);
        l.flush("orig");
        let r: Vec<&D> = c.iter().filter(|d| d.0 == "1").collect();
        println!("{}", r.len());
    }
    l.flush("clones");
    {
        let a = l.d("shadow1");
        let a = D(format!("{}x", a.0), a.1.clone());
        let b;
        {
            let t = l.d("inner");
            b = t;
        }
        l.flush("nested");
        let _z = (a, b);
    }
    l.flush("tuple");
    {
        let d = l.d("cap");
        let f = move |s: &str| format!("{}{s}", d.0);
        println!("{}", f("!"));
        let g: Box<dyn Fn(&str) -> String> = Box::new(f);
        println!("{}", g("?"));
        l.flush("closure");
    }
    l.flush("closure2");
    {
        let arr = [l.d("r1"), l.d("r2")];
        let [x, _y] = arr;
        drop(x);
        l.flush("array");
    }
    l.flush("array2");
    {
        let s = Some(l.d("some"));
        if let Some(ref d) = s {
            println!("{}", d.0);
        }
        match &s {
            Some(d) if d.0.len() > 3 => println!("long"),
            _ => println!("short"),
        }
        l.flush("by ref");
        let u = s.unwrap_or_else(|| l.d("never"));
        println!("{}", u.0);
    }
    l.flush("unwrap");
    let depth = Cell::new(0);
    println!("{}", fact(3, &depth));
    let p = Pool {
        free: RefCell::new(vec![1, 2]),
    };
    {
        let a = p.get().unwrap();
        println!("{} {}", a.id, p.count());
        {
            let b = p.get();
            println!(
                "{:?} {} {}",
                b.as_ref().map(|b| b.id),
                p.count(),
                p.get().is_none()
            );
        }
        println!("{}", p.count());
    }
    println!("{}", p.count());
    println!("{}", p.get().map(|x| x.id).unwrap_or(0) + p.count() as u32);
    let c = RefCell::new("hello world".to_string());
    {
        let w = first_word(&c);
        println!("{} {} {}", &*w, w.len(), c.try_borrow_mut().is_err());
    }
    c.borrow_mut().push('!');
    println!("{}", c.borrow());
    let shared = Rc::new(RefCell::new(vec![1, 2, 3]));
    let s2 = Rc::clone(&shared);
    let total: i32 = shared.borrow().iter().map(|x| x * s2.borrow().len() as i32).sum();
    println!("{total}");
    for x in shared.borrow_mut().iter_mut() {
        *x += 1;
    }
    if shared.borrow().len() == 3 {
        s2.borrow_mut().push(9);
    }
    match shared.borrow().first() {
        Some(n) => println!("{n} {:?}", s2.borrow()),
        None => {}
    }
    let n = {
        let b = shared.borrow();
        b[0] + b[1]
    };
    shared.borrow_mut().push(n);
    println!("{:?}", shared);
    let m = Arc::new(Mutex::new(vec![1]));
    m.lock().unwrap().push(2);
    {
        let mut g = m.lock().unwrap();
        g.push(3);
        let s: i32 = g.iter().sum();
        println!("{s}");
    }
    if let Ok(mut g) = m.lock() {
        g.clear();
    }
    println!("{:?}", m.lock().unwrap());
    println!("{}", Arc::try_unwrap(m).is_ok());
    let mut rc = Rc::new(5);
    *Rc::make_mut(&mut rc) += 1;
    let r2 = rc.clone();
    *Rc::make_mut(&mut rc) += 1;
    println!("{} {}", rc, r2);
    println!("{:?}", Rc::get_mut(&mut rc));
    let mut v = vec![l.d("w1"), l.d("w2"), l.d("w3")];
    v.swap_remove(0);
    l.flush("swap_remove");
    v[0] = l.d("w4");
    l.flush("index");
    v.drain(..1);
    l.flush("drain");
    v.clear();
    l.flush("clear");
    let mut o = Some(l.d("o"));
    o = None;
    l.flush("none");
    println!("{}", o.is_none());
}
