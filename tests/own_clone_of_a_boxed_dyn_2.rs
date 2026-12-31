trait P { fn bc(&self) -> Box<dyn P>; fn n(&self) -> i32; fn inc(&mut self); } #[derive(Clone)] struct Q(i32); impl P for Q { fn bc(&self) -> Box<dyn P> { Box::new(self.clone()) } fn n(&self) -> i32 { self.0 } fn inc(&mut self) { self.0 += 1; } }
impl Clone for Box<dyn P> { fn clone(&self) -> Self { self.bc() } }
fn cl(b: &Box<dyn P>) -> Box<dyn P> { b.clone() }
fn main() { let d: Box<dyn P> = Box::new(Q(1)); let e = &d; let mut f = e.clone(); f.inc(); println!("{} {}", d.n(), f.n()); let mut g = cl(&d); g.inc(); g.inc(); println!("{} {}", d.n(), g.n());
  let v = vec![d]; let mut w: Vec<Box<dyn P>> = v.iter().map(|x| x.clone()).collect(); w[0].inc(); println!("{} {}", v[0].n(), w[0].n()); }
