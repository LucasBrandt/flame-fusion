trait Rng { fn nx(&mut self) -> u32; } struct X(u32); impl Rng for X { fn nx(&mut self) -> u32 { self.0 += 1; self.0 } } struct Y(u32); impl Rng for Y { fn nx(&mut self) -> u32 { self.0 += 2; self.0 } } impl<R: Rng + ?Sized> Rng for &mut R { fn nx(&mut self) -> u32 { (**self).nx() } }
trait Ext: Rng { fn two(&mut self) -> u32 { self.nx() * 100 + self.nx() } fn gen<T: From<u8>>(&mut self) -> T { T::from(self.nx() as u8) } } impl<R: Rng + ?Sized> Ext for R {}
fn t(r: &mut dyn Rng) -> (u32, u64) { (r.two(), r.gen::<u64>()) } fn b(mut r: Box<dyn Rng>) -> u32 { r.two() }
fn main() { println!("{:?} {:?} {}", t(&mut X(1)), t(&mut Y(1)), X(5).two()); println!("{}", b(Box::new(Y(9)))); }
