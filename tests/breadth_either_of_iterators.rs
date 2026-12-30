enum Either<L, R> { L(L), R(R) }
impl<L: Iterator, R: Iterator<Item = L::Item>> Iterator for Either<L, R> { type Item = L::Item; fn next(&mut self) -> Option<Self::Item> { match self { Either::L(l) => l.next(), Either::R(r) => r.next() } } }
struct Ty1(i32); struct D(i32); impl Drop for D { fn drop(&mut self) { println!("d{}", self.0); } }
fn val<'a>(tys: &'a [Ty1], one: bool, t: &'a Ty1) -> Option<impl Iterator<Item = &'a Ty1>> { let i = if one { Either::L(std::iter::once(t)) } else { Either::R(std::iter::empty()) }; if tys.is_empty() { None } else { Some(i.chain(tys)) } }
fn main() { println!("{:?} {:?}", two::go(true, &[1]), two::go(false, &[2])); let _d = D(1); println!("{}", val(&[Ty1(1), Ty1(2)], true, &Ty1(3)).unwrap().map(|t| t.0).sum::<i32>()); println!("{}", val(&[Ty1(1)], false, &Ty1(3)).unwrap().count()); let e = if _d.0 > 0 { Either::L(vec![1u64].into_iter()) } else { Either::R(std::iter::empty()) }; println!("{} {:?}", 1, e.collect::<Vec<_>>()); }
mod two { pub enum Two<L, R> { L(L), R(R) } impl<L, R, T> Iterator for Two<L, R> where L: Iterator<Item = T>, R: Iterator<Item = T> { type Item = T; fn next(&mut self) -> Option<T> { match self { Two::L(l) => l.next(), Two::R(r) => r.next() } } }
pub fn go(one: bool, more: &[u8]) -> Vec<u8> { let i = if one { Two::L(std::iter::once(&7u8)) } else { Two::R(std::iter::empty()) }; i.chain(more).copied().collect() } }
