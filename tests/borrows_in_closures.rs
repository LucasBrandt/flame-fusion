use std::cell::*; use std::fmt; use std::rc::Rc;
fn t(name: &str, f: impl FnOnce()) { let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)); println!("{name}: {}", if r.is_ok() { "ok" } else { "panic" }); }
#[derive(Debug, PartialEq, Eq)] struct G { c: RefCell<i32>, k: RefCell<Vec<i32>>, me: RefCell<Option<Rc<G>>> }
impl fmt::Display for G { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{}", self.c.borrow()) } }
fn show(g: &G) -> String { format!("<{g}>") }
fn add(a: i32, s: String) -> String { format!("{a}{s}") }
thread_local!(static L: RefCell<Vec<i32>> = RefCell::new(vec![]));
fn main() {
  let g = Rc::new(G { c: RefCell::new(3), k: RefCell::default(), me: RefCell::default() });
  t("rw", || { g.c.replace_with(|v| *v + *g.c.borrow()); });
  t("rw2", || { println!("{}", g.k.replace_with(|v| { v.push(1); vec![2] }).len()); });
  t("show", || println!("{}", add(*g.c.borrow_mut(), show(&g))));
  t("shared", || println!("{}", add(*g.c.borrow(), show(&g))));
  t("push", || { g.k.borrow_mut().push(show(&g).len() as i32); });
  t("rc clone", || { *g.me.borrow_mut() = Some(g.clone()); });
  t("cycle", || { println!("{}", g.me.borrow().as_ref().unwrap() == &g); });
  t("take", || { let old = g.me.borrow_mut().take(); println!("{}", old == Some(g.clone())); });
  t("map", || { let v: Vec<String> = g.k.borrow().iter().map(|x| add(*x, show(&g))).collect(); println!("{v:?}"); });
  t("map mut", || { let v: Vec<String> = g.k.borrow_mut().iter_mut().map(|x| { *x += 1; add(*x, format!("{:?}", g.k)) }).collect(); println!("{v:?}"); });
  t("map mut", || { for x in g.k.borrow_mut().iter_mut() { *x += 1; println!("{x} {:?}", g) } });
  t("if let", || { if let Some(x) = g.k.borrow_mut().first_mut() { *x += 1; println!("{:?}", g.k) } });
  t("match", || match g.k.borrow().len() { n => { g.k.borrow_mut().push(n as i32) } });
  t("while", || while let Some(x) = g.k.borrow_mut().pop() { if x == 0 { g.k.borrow_mut().push(1) } });
  t("while", || while let Some(x) = { let mut b = g.k.borrow_mut(); b.pop() } { println!("{x}"); });
  t("tl", || L.with(|l| { l.borrow_mut().push(1); println!("{:?} {:?}", l, l.borrow_mut()) }));
  t("tl", || L.with_borrow_mut(|l| { l.push(1); println!("{:?}", L.take()) }));
  t("tl", || println!("{:?}", L.replace(L.take())));
  t("tl", || L.with(|l| { println!("{:?}", l.replace({ let mut v = l.borrow().clone(); v.push(4); v })); println!("{:?}", l) }));
  t("mem", || { let _ = std::mem::replace(&mut *g.c.borrow_mut(), 4); println!("{:?}", std::mem::take(&mut *g.c.borrow_mut())); });
  t("dbg", || { let r = dbg!(&g.c, g.c.borrow_mut()); println!("{}", r.1) });
  t("assert", || assert_eq!(g.c, { let x = g.c.borrow_mut(); RefCell::new(*x) }));
  t("assert", || assert_eq!(*g.c.borrow_mut(), 6, "{:?}", g));
  t("write", || { use std::fmt::Write; let s = RefCell::new(String::new()); write!(s.borrow_mut(), "{:?}", s).unwrap(); println!("{s:?}"); });
}
