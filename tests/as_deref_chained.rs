// `as_deref()` of an Option<Rc<B>> next to other references to a B.
use std::rc::Rc;
#[derive(Debug, Clone)] struct B { n: i32 } struct F { body: Option<B> } struct G { c: Option<Rc<B>>, d: Vec<Rc<F>>, e: Option<Box<B>> }
impl G { fn f(&self) -> i32 { if let Some(b) = self.c.as_deref().or(self.d[0].body.as_ref()) { b.n } else { 0 } }
  fn g(&self) -> i32 { let x = self.c.as_deref(); let y = self.d[0].body.as_ref(); x.or(y).map_or(0, |b| b.n) + self.c.as_deref().map_or(0, |b| b.n) + self.c.as_ref().map(|r| &**r).or(y).unwrap().n }
  fn h(&self) -> i32 { let x: Option<&B> = self.c.as_deref(); x.map_or(1, |b| b.n) + match self.c.as_deref() { Some(b) => b.n, None => 5 } + self.e.as_deref().or(self.c.as_deref()).unwrap().n + self.c.as_deref().or(self.e.as_deref()).unwrap().n + self.c.as_deref().or_else(|| self.d[0].body.as_ref()).unwrap().n + self.c.as_deref().unwrap_or(&B { n: 7 }).n + self.c.as_deref().xor(None).unwrap().n } }
fn main() { let mut g = G { c: Some(Rc::new(B { n: 1 })), d: vec![Rc::new(F { body: Some(B { n: 2 }) })], e: Some(Box::new(B { n: 3 })) }; println!("{} {} {}", g.f(), g.g(), g.h()); g.c = None; println!("{}", g.f()); }
