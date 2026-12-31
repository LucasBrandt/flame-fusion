trait P { fn n(&self) -> u32; fn d(&self) -> Box<dyn P>; }
struct A(u32); impl P for A { fn n(&self) -> u32 { self.0 } fn d(&self) -> Box<dyn P> { println!("d{}", self.0); Box::new(A(self.0 + 10)) } }
impl Clone for Box<dyn P> { fn clone(&self) -> Self { self.d() } }
struct H { a: Box<dyn P>, v: Vec<Box<dyn P>>, n: String, k: u32 }
fn b(n: u32) -> Box<dyn P> { Box::new(A(n)) }
fn p(i: impl Iterator<Item = Box<dyn P>>) { println!("{:?}", i.map(|x| x.n()).collect::<Vec<_>>()); }
fn iterators() {
  let i = vec![b(1), b(2)].into_iter(); let mut j = i.clone(); j.next(); p(j.clone()); p(i); p(j);
  let i = [b(1), b(2)].into_iter(); p(i.clone()); p(i);
  let i = Some(b(3)).into_iter(); p(i.clone()); p(i);
  let i = std::iter::once(b(4)); p(i.clone()); p(i);
  let i = std::iter::repeat(b(5)).take(2); p(i.clone()); p(i);
  let i = vec![b(6), b(7)].into_iter().chain(Some(b(8))); p(i.clone()); p(i.rev());
  let mut i = vec![b(1), b(2)].into_iter().peekable(); i.peek(); p(i.clone()); p(i);
  let i = vec![b(1), b(2)].into_iter().enumerate().map(|(i, x)| { println!("{}", i); x }).filter(|x| x.n() > 0).skip(1); p(i.clone()); p(i);
  p(vec![b(1), b(2)].into_iter().cycle().take(5));
  let v = vec![b(1)]; let i = v.iter(); println!("{}", i.clone().count()); p(i.cloned());
  let c = std::cell::Cell::new(1); let i = vec![&c, &c].into_iter(); for x in i.clone() { x.set(x.get() + 1); } println!("{} {}", c.get(), i.count());
  let i = (0..3).scan((b(1), 0), |s, x| { s.1 += x; Some(s.0.n() + s.1) }); println!("{:?}", i.clone().collect::<Vec<_>>()); println!("{:?}", i.collect::<Vec<_>>());
  let c = std::cell::Cell::new(1); let i = (0..3).scan(&c, |s, x| { s.set(s.get() + x); Some(s.get()) }); println!("{:?}", i.clone().collect::<Vec<_>>()); println!("{:?} {}", i.collect::<Vec<_>>(), c.get());
  let i = std::iter::successors(Some(b(1)), |x| if x.n() < 4 { Some(b(x.n() + 1)) } else { None }); p(i.clone()); p(i);
  let c = std::cell::Cell::new(1); let mut i = std::iter::once(&c).chain(Some(&c)).peekable(); i.peek(); for x in i.clone() { x.set(x.get() + 1); } println!("{} {}", c.get(), i.count());
  let c = std::cell::Cell::new(1); let i = std::iter::repeat(&c).take(3); for x in i.clone() { x.set(x.get() + 1); } println!("{} {}", c.get(), i.count());
}
fn main() {
  let x = b(5); let f = move || x.n(); let g = f.clone(); println!("{} {}", f(), g());
  let v = vec![b(1), b(2)]; let o = Some((b(3), 1)); let f = move || v.iter().map(|x| x.n()).sum::<u32>() + o.as_ref().unwrap().0.n(); let g = f.clone(); println!("{} {}", f(), g());
  let h = H { a: b(1), v: vec![b(2)], n: "s".to_string(), k: 1 }; let f = move || h.a.n() + h.v[0].n() + h.n.len() as u32 + h.k; let g = f.clone(); let k = g.clone(); println!("{} {} {}", f(), g(), k());
  let t = (b(1), b(2)); let f = move || { let c = t.1.clone(); c.n() + t.0.n() }; let g = f.clone(); println!("{} {}", f(), g());
  let c = std::cell::Cell::new(1); let t = (&c, 5); let f = move || { t.0.set(t.0.get() + t.1); t.0.get() }; let g = f.clone(); println!("{} {} {}", f(), g(), c.get());
  let c = std::cell::Cell::new(1); let w = vec![&c, &c]; let f = move || { w[0].set(w[1].get() + 1); w[0].get() }; let g = f.clone(); println!("{} {} {}", f(), g(), c.get());
  iterators();
}
