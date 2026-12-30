use std::cell::*; use std::fmt; use std::rc::Rc; use std::collections::HashMap;
struct W { c: RefCell<Vec<i32>>, n: i32 }
impl fmt::Display for W { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "W{:?}", self.c.borrow()) } }
impl PartialEq for W { fn eq(&self, o: &W) -> bool { *self.c.borrow() == *o.c.borrow() } }
impl std::ops::Add<usize> for &W { type Output = usize; fn add(self, o: usize) -> usize { self.c.borrow().len() + o } }
impl std::ops::Index<usize> for W { type Output = i32; fn index(&self, i: usize) -> &i32 { let _ = self.c.borrow().len(); let _ = i; &self.n } }
impl std::ops::Not for &W { type Output = usize; fn not(self) -> usize { self.c.borrow().len() } }
struct D(Rc<RefCell<Vec<D>>>, i32); impl Drop for D { fn drop(&mut self) { println!("drop {} sees {:?}", self.1, self.0.try_borrow().map(|v| v.len()).is_ok()); } }
fn t(name: &str, f: impl FnOnce()) { let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)); println!("{name}: {}", if r.is_ok() { "ok" } else { "panic" }); }
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)] struct G { c: RefCell<i32> }
fn main() {
  let w = W { c: RefCell::new(vec![1]), n: 1 };
  t("display", || println!("{} {:?}", w, w.c.borrow_mut()));
  t("display2", || println!("{:?} {}", w.c.borrow_mut(), w));
  t("to_string", || println!("{:?} {}", w.c.borrow_mut().len(), w.to_string()));
  t("eq", || println!("{:?} {}", w.c.borrow_mut().push(1), w == w));
  t("add", || println!("{}", &w + w.c.borrow_mut().len()));
  t("index", || println!("{} {}", w.c.borrow_mut().len(), w[0]));
  t("not", || println!("{} {}", w.c.borrow_mut().len(), !&w));
  t("not2", || { let n = w.c.borrow_mut().len() + !&w; println!("{n}") });
  let g = G { c: RefCell::new(3) };
  t("clone2", || println!("{} {:?}", g.c.borrow_mut(), g.c.clone()));
  t("geq", || println!("{} {:?}", g.c.borrow_mut(), g == G::default()));
  t("glt", || println!("{} {:?}", g.c.borrow_mut(), g < G::default()));
  t("ceq", || println!("{} {:?}", g.c.borrow_mut(), g.c == RefCell::new(3)));
  t("replace", || { g.c.replace(*g.c.borrow() + 1); });
  t("replace2", || { let x = g.c.replace(*g.c.borrow_mut() + 1); println!("{x}") });
  t("swap", || { let x = (*g.c.borrow(), g.c.swap(&RefCell::new(1))); println!("{x:?}") });
  t("take", || { let x = *g.c.borrow() + g.c.take(); println!("{x:?}") });
  t("replace_with", || { let x = *g.c.borrow() + g.c.replace_with(|v| *v + 1); println!("{x:?}") });
  t("dbg", || println!("{} {:?}", g.c.borrow_mut(), Some(&g)));
  let s = Rc::new(RefCell::new(vec![])); for i in 0..3 { let d = D(s.clone(), i); s.borrow_mut().push(d); }
  t("pop", || { s.borrow_mut().pop(); });
  t("pop2", || { let _ = s.borrow_mut().pop(); });
  t("pop3", || { drop(s.borrow_mut().pop()); });
  let m: RefCell<HashMap<i32, i32>> = RefCell::default();
  t("entry", || { *m.borrow_mut().entry(1).or_insert(m.borrow().len() as i32) += 1; });
  t("insert", || { m.borrow_mut().insert(1, m.borrow().len() as i32); });
  t("assign", || { *g.c.borrow_mut() = *g.c.borrow() + 1; });
  t("addassign", || { *g.c.borrow_mut() += *g.c.borrow(); });
  t("addassign v", || { w.c.borrow_mut()[0] += w.c.borrow()[0]; });
  t("addassign v", || { w.c.borrow_mut()[0] = w.c.borrow()[0]; });
  t("extend", || { w.c.borrow_mut().extend(w.c.borrow().iter()); });
  t("extend", || { w.c.borrow_mut().extend_from_slice(&w.c.borrow()); });
  t("swap", || std::mem::swap(&mut *w.c.borrow_mut(), &mut *w.c.borrow_mut()));
  println!("{:?} {:?}", w.c, g);
}
