trait P { fn bc(&self) -> Box<dyn P>; fn n(&self) -> i32; } struct Q(i32); impl P for Q { fn bc(&self) -> Box<dyn P> { Box::new(Q(self.0 + 1)) } fn n(&self) -> i32 { self.0 } }
impl Clone for Box<dyn P> { fn clone(&self) -> Self { self.bc() } }
fn main() { let d: Box<dyn P> = Box::new(Q(1)); let e = &d; println!("{}", e.clone().n()); println!("{}", d.clone().n()); println!("{}", (*e).clone().n()); let h: Box<dyn P> = e.clone(); println!("{}", h.n()); }
