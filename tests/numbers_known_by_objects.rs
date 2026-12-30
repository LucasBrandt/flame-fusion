struct Tw<A, B>(A, B);
impl<A: Iterator<Item = u8>, B: Iterator<Item = u8>> Iterator for Tw<A, B> { type Item = u8; fn next(&mut self) -> Option<u8> { self.0.next().or_else(|| self.1.next()) } }
enum Ei<A, B> { A(A), B(B) }
impl<A: Iterator<Item = u8>, B: Iterator<Item = u8>> Iterator for Ei<A, B> { type Item = u8; fn next(&mut self) -> Option<u8> { match self { Ei::A(a) => a.next(), Ei::B(b) => b.next() } } }
fn sum(b: Box<dyn Iterator<Item = u8>>) -> u8 { b.fold(0, |a, b| a.wrapping_add(b)) }
fn main() {
    println!("{}", sum(Box::new(Tw(std::iter::once(200), std::iter::once(3 << 6).map(|x| x + 1)))));
    println!("{}", sum(Box::new(Ei::<_, std::iter::Empty<u8>>::A(std::iter::once(!0).map(|x| x)))));
    let mut e: Ei<std::iter::Empty<u8>, _> = Ei::B(vec![1, !1].into_iter());
    let d: &mut dyn Iterator<Item = u8> = &mut e; println!("{:?}", d.collect::<Vec<_>>());
}
