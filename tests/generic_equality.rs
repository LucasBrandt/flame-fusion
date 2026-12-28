use std::fmt::Debug;
struct Guard<T, D, F> where F: FnMut(&D, &mut T) { value: T, data: D, f: F }
impl<T, D, F> Drop for Guard<T, D, F> where F: FnMut(&D, &mut T) { fn drop(&mut self) { (self.f)(&self.data, &mut self.value) } }
struct L { len: u32 }
fn fill(l: &mut L) { let mut g = Guard { value: &mut l.len, data: 3usize, f: move |&n, len| { **len = n as u32; } }; g.data += 2; }
trait Array { type Item; }
impl<T, const N: usize> Array for [T; N] { type Item = T; }
struct SV<A: Array> { v: Vec<A::Item> }
impl<A: Array, I: std::slice::SliceIndex<[A::Item]>> std::ops::Index<I> for SV<A> { type Output = I::Output; fn index(&self, i: I) -> &I::Output { &self.v[i] } }
impl<A: Array, B: Array> PartialEq<SV<B>> for SV<A> where A::Item: PartialEq<B::Item> { fn eq(&self, o: &SV<B>) -> bool { self[..] == o[..] } }
impl<A: Array> std::ops::Deref for SV<A> { type Target = [A::Item]; fn deref(&self) -> &[A::Item] { &self.v } }
impl<A: Array> std::ops::DerefMut for SV<A> { fn deref_mut(&mut self) -> &mut [A::Item] { let n = self.v.len(); let p = self.v.as_mut_ptr(); unsafe { std::slice::from_raw_parts_mut(p, n) } } }
fn show<T: Debug>(t: T) { println!("{:?}", t); }
fn main() {
    let mut l = L { len: 0 }; fill(&mut l); println!("{}", l.len);
    let a: SV<[u8; 2]> = SV { v: vec![1, 2, 3] }; let mut b: SV<[u8; 4]> = SV { v: vec![1, 2, 3] };
    show(a == b); b.swap(0, 2); show(&b.v); show(a == b);
    let c: SV<[u8; 4]> = SV { v: vec![3, 2, 1] }; show(vec![Some(&b)] == vec![Some(&c)]); show(vec![a] == vec![SV::<[u8; 2]> { v: vec![1u8, 2, 3] }]);
    println!("{} {}", std::mem::size_of::<std::net::TcpStream>(), std::mem::size_of::<Option<std::fs::File>>());
}
