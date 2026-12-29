use std::borrow::Cow; use std::ops::{Deref, DerefMut}; #[derive(Clone, Debug)] enum Bd { E, H(Vec<u64>) }
impl Deref for Bd { type Target = [u64]; fn deref(&self) -> &[u64] { match self { Bd::E => &[], Bd::H(v) => v } } } impl DerefMut for Bd { fn deref_mut(&mut self) -> &mut [u64] { match self { Bd::E => &mut [], Bd::H(v) => v } } }
#[derive(Clone)] struct Bu { data: Bd }
fn a(n: Cow<'_, Bu>) -> u64 { let mut d: Vec<u64> = Vec::new(); d.extend(n.data.iter()); d[0] >> 1 } fn b(n: &Bu) -> u64 { let mut d: Vec<u64> = Vec::new(); d.extend(n.data.iter()); d[0] >> 1 } fn c(n: Cow<'_, Bu>) -> Vec<u64> { n.data.iter().map(|x| x + 1).collect() } fn e(n: std::rc::Rc<Bu>) -> u64 { let mut d: Vec<u64> = Vec::new(); d.extend(n.data.iter()); d[0] >> 1 }
fn main() { let n = Bu { data: Bd::H(vec![3, 5]) }; println!("{} {} {:?} {}", a(Cow::Borrowed(&n)), b(&n), c(Cow::Owned(n.clone())), e(std::rc::Rc::new(n))); }
