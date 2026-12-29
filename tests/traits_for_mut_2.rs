trait Get { fn get(&mut self) -> u32; fn show(&self) -> &'static str; } impl Get for () { fn get(&mut self) -> u32 { 0 } fn show(&self) -> &'static str { "unit" } }
impl<T: Get> Get for &mut T { fn get(&mut self) -> u32 { T::get(self) + 1 } fn show(&self) -> &'static str { "ref" } }
fn one(m: &mut ()) -> impl Get + use<'_> { m } fn two<'a>(m: &'a mut ()) -> Box<dyn Get + 'a> { Box::new(m) } fn th(n: usize, m: &mut ()) -> impl Get + use<'_> { if n > 0 { let mut i = one(m); println!("{}", i.get()); } m }
fn main() { println!("{} {}", one(&mut ()).get(), one(&mut ()).show()); println!("{} {}", two(&mut ()).get(), two(&mut ()).show()); println!("{}", th(1, &mut ()).get()); let mut u = (); let mut r = &mut u; println!("{} {}", r.get(), (&mut r).get()); }
