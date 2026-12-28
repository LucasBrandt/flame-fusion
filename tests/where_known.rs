struct Std;
trait Dist<T> { fn sample<R: Src>(&self, r: &mut R) -> T; }
trait Src { fn next(&mut self) -> u32; fn gen<T>(&mut self) -> T where Std: Dist<T>, Self: Sized { Std.sample(self) } }
impl Dist<u32> for Std { fn sample<R: Src>(&self, r: &mut R) -> u32 { r.next() } }
impl Dist<u64> for Std { fn sample<R: Src>(&self, r: &mut R) -> u64 { let a: u32 = r.gen(); let b: u32 = r.gen(); a as u64 * 100 + b as u64 } }
impl Dist<String> for Std { fn sample<R: Src>(&self, r: &mut R) -> String { format!("#{}", r.gen::<u64>()) } }
struct C(u32);
impl Src for C { fn next(&mut self) -> u32 { self.0 += 1; self.0 } }
trait Array { type Item; fn size() -> usize; }
impl<T> Array for [T; 4] { type Item = T; fn size() -> usize { 4 } }
struct Small<A: Array> { v: Vec<A::Item> }
impl<A: Array> Small<A> { fn new() -> Self { Small { v: Vec::new() } } }
impl<A: Array> Extend<A::Item> for Small<A> { fn extend<I: IntoIterator<Item = A::Item>>(&mut self, it: I) { for x in it { self.v.push(x); } } }
impl<A: Array> std::iter::FromIterator<A::Item> for Small<A> {
    fn from_iter<I: IntoIterator<Item = A::Item>>(it: I) -> Small<A> { let mut v = Small::new(); v.extend(it); v }
}
fn main() {
    let mut c = C(0);
    let s: String = c.gen(); let n: u64 = c.gen();
    println!("{} {}", s, n);
    let v: Small<[u8; 4]> = (1..4u8).collect();
    println!("{:?} {}", v.v, <[u8; 4] as Array>::size());
}
