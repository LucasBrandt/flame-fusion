trait Wd: Copy + Default { type Bytes: Sized + AsRef<[u8]> + for<'a> TryFrom<&'a [u8]>; fn b(self) -> Self::Bytes; } impl Wd for u32 { type Bytes = [u8; 4]; fn b(self) -> [u8; 4] { self.to_le_bytes() } } impl Wd for u64 { type Bytes = [u8; 8]; fn b(self) -> Self::Bytes { self.to_le_bytes() } }
trait Gen { type Output; fn gen(&mut self) -> Self::Output; } struct C; impl Gen for C { type Output = [u32; 2]; fn gen(&mut self) -> [u32; 2] { [7, 9] } }
struct B<G: Gen> { r: G::Output, g: G }
impl<W: Wd, const N: usize, G: Gen<Output = [W; N]>> B<G> { fn fill(&mut self, d: &mut [u8]) { self.r = self.g.gen(); let mut s = self.r[0..].iter(); s.next(); if let Some(x) = s.next() { let n = d.len(); d.copy_from_slice(&x.b().as_ref()[..n]); } } }
fn two<W: Wd>(w: W, n: usize) -> usize { w.b().as_ref()[..n].len() + w.b().as_ref().len() }
fn main() { let mut b = B { r: [0, 0], g: C }; let mut d = [1u8; 3]; b.fill(&mut d); println!("{d:?} {} {}", two(5u32, 2), two(5u64, 3)); }
