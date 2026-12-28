trait Array { type Item; fn cap() -> usize; }
impl<T> Array for [T; 2] { type Item = T; fn cap() -> usize { 2 } }
struct SV<A: Array> { v: Vec<A::Item> }
struct IntoIt<A: Array> { data: SV<A>, at: usize }
impl<A: Array> SV<A> { fn as_slice(&self) -> &[A::Item] { &self.v } }
impl<'a, A: Array> From<&'a [A::Item]> for SV<A> where A::Item: Clone { fn from(s: &'a [A::Item]) -> Self { SV { v: s.iter().cloned().collect() } } }
impl<A: Array> From<A> for SV<A> { fn from(_: A) -> Self { SV { v: Vec::new() } } }
impl<A: Array> From<Vec<A::Item>> for SV<A> { fn from(v: Vec<A::Item>) -> Self { SV { v } } }
impl<A: Array> IntoIterator for SV<A> where A::Item: Clone { type Item = A::Item; type IntoIter = IntoIt<A>; fn into_iter(self) -> Self::IntoIter { IntoIt { data: self, at: 0 } } }
impl<A: Array> IntoIt<A> { fn as_slice(&self) -> &[A::Item] { &self.data.v[self.at..] } }
impl<A: Array + Clone> Clone for IntoIt<A> where A::Item: Clone { fn clone(&self) -> IntoIt<A> { SV::from(self.as_slice()).into_iter() } }
impl<A: Array> Iterator for IntoIt<A> where A::Item: Clone { type Item = A::Item; fn next(&mut self) -> Option<A::Item> { let x = self.data.v.get(self.at).cloned(); self.at += 1; x } }
struct Drain<'a> { v: &'a mut Vec<i32> }
impl<'a> Iterator for Drain<'a> { type Item = i32; fn next(&mut self) -> Option<i32> { self.v.pop() } }
impl<'a> Drop for Drain<'a> { fn drop(&mut self) { print!("[drop "); self.for_each(drop); println!("{}]", self.v.len()); } }
fn main() {
    let s: SV<[u8; 2]> = SV::from(vec![1, 2, 3]);
    let mut it = s.into_iter(); it.next();
    let c = it.clone();
    println!("{:?} {:?}", c.collect::<Vec<_>>(), it.count());
    let mut v = vec![1, 2, 3];
    { let mut d = Drain { v: &mut v }; println!("{:?}", d.next()); }
    println!("{:?}", v);
    let mut w = vec![4, 5];
    println!("{}", Drain { v: &mut w }.map(|x| x * 2).sum::<i32>());
}
