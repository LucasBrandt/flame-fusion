#[derive(Clone)] struct Test(u128);
impl Iterator for &mut Test { type Item = i32; fn next(&mut self) -> Option<Self::Item> { None } fn nth(&mut self, n: usize) -> Option<Self::Item> { self.0 += n as u128 + 1; None } }
enum Either<L, R> { L(L), R(R) }
impl<L: Iterator, R: Iterator<Item = L::Item>> Iterator for Either<L, R> { type Item = L::Item; fn next(&mut self) -> Option<Self::Item> { match self { Either::L(l) => l.next(), Either::R(r) => r.next() } } }
struct B(Vec<i32>); impl B { fn it(&self, all: bool) -> impl Iterator<Item = &i32> + '_ { if all { Either::L(self.0.iter()) } else { Either::R(self.0.iter().filter(|x| **x > 1)) } } }
enum Ty1 { A, B } struct Fd { tys: Vec<Ty1> }
impl Fd { fn go(&self, one: bool, t: &Ty1) -> usize { let i = if one { Either::L(std::iter::once(t)) } else { Either::R(std::iter::empty()) }; self.tys.iter().chain(i).map(|t| match t { Ty1::A => 1, Ty1::B => 10 }).sum() } }
fn main() { println!("{}", Fd { tys: vec![Ty1::A, Ty1::B] }.go(true, &Ty1::B)); let mut it = Test(0); let mut s = (&mut it).step_by(usize::MAX); println!("{:?} {:?}", s.next(), s.nth(usize::MAX)); println!("{}", it.0); let b = B(vec![1, 2]); println!("{:?} {:?}", b.it(true).collect::<Vec<_>>(), b.it(false).map(|x| x + 1).collect::<Vec<_>>()); }
