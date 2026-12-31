// `impl Sum<Mine> for u64` and std's own sums next to it, also in an Option or a Result.
#[derive(Clone, Copy)] struct M(i32); impl std::iter::Sum<M> for u64 { fn sum<I: Iterator<Item = M>>(i: I) -> u64 { let mut t = 0; for m in i { t += m.0 as u64 * 100 } t } }
impl<'a> std::iter::Sum<&'a M> for u64 { fn sum<I: Iterator<Item = &'a M>>(i: I) -> u64 { let mut t = 0; for m in i { t += m.0 as u64 * 1000 } t } }
impl std::iter::Sum<M> for String { fn sum<I: Iterator<Item = M>>(i: I) -> String { let mut t = String::new(); for m in i { t += &m.0.to_string() } t } }
fn main() { let v = vec![M(1), M(2)]; let a: u64 = std::iter::Sum::sum(v.iter()); let b = <u64 as std::iter::Sum<M>>::sum(v.clone().into_iter()); println!("{a} {b}"); let s: String = std::iter::Sum::sum(v.into_iter()); println!("{s}"); more(); }
fn more() { let v = || vec![Ok::<M, i32>(M(3)), Ok(M(4))].into_iter(); let r: Result<u64, i32> = v().sum(); println!("{r:?}"); let o: Option<u64> = vec![Some(M(3)), None].into_iter().sum(); println!("{o:?}"); let t = v().map(|m| m.unwrap()).sum::<String>(); println!("{t}"); let q: u64 = [1u64, 2].iter().sum(); println!("{q}"); }
