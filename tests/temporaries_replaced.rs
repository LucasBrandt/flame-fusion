struct D(u32); impl Drop for D { fn drop(&mut self) { println!("~{}", self.0); } }
fn s(x: &mut Option<D>, n: u32) { *x = Some(D(n)); println!("set"); }
trait T { fn n(&self) -> u32; } impl T for D { fn n(&self) -> u32 { self.0 } } struct F { d: D } impl T for F { fn n(&self) -> u32 { self.d.0 + 100 } }
fn b(x: &mut Box<dyn T>, n: u32) -> u32 { *x = Box::new(F { d: D(n) }); println!("set"); x.n() }
fn mk(n: u32) -> Box<dyn T> { Box::new(D(n)) }
fn main() { s(&mut Some(D(1)), 2); println!("a"); let r = &mut Some(D(3)); s(r, 4); println!("b"); println!("{}", b(&mut mk(5), 6)); let r = &mut mk(7); b(r, 8); println!("{}", b(&mut (Box::new(D(9)) as Box<dyn T>), 10)); println!("c"); std::mem::swap(&mut mk(11), r); println!("{}", r.n()); }
