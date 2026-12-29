// What a wrapper goes over is what its impl asks of what is in it.
struct Sink(Vec<u8>, usize);
impl Extend<u8> for Sink { fn extend<T: IntoIterator<Item = u8>>(&mut self, iter: T) { let iter = iter.into_iter(); let (lower, _) = iter.size_hint(); self.1 = lower; for b in iter { self.0.push(b); } } }
impl<'a> Extend<&'a u8> for Sink { fn extend<T: IntoIterator<Item = &'a u8>>(&mut self, iter: T) { self.extend(iter.into_iter().copied()) } }
impl Extend<Vec<u8>> for Sink { fn extend<T: IntoIterator<Item = Vec<u8>>>(&mut self, iter: T) { for b in iter { self.extend(b); } } }
fn main() {
    struct Iter<I>(I);
    impl<I: Iterator<Item = u8>> Iterator for Iter<I> { type Item = u8; fn next(&mut self) -> Option<u8> { self.0.next() } fn size_hint(&self) -> (usize, Option<usize>) { (5, None) } }
    let mut s = Sink(vec![], 0); s.extend(Iter(std::iter::repeat(0).take(10))); println!("{} {}", s.0.len(), s.1); s.extend(&[1u8, 2]); println!("{:?}", s.0);
    println!("{}", Iter([1u8, 2].into_iter()).sum::<u8>());
}
