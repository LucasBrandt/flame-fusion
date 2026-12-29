// Versions of one generic type are types of their own, for operators, conversions, coercions and names.
use std::ops::{Deref, DerefMut, Add, Index}; use std::rc::Rc; use std::any::type_name_of_val as tn;
#[derive(Debug, Clone, Copy)] struct W<T>(T);
impl<T> Deref for W<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
impl<T> DerefMut for W<T> { fn deref_mut(&mut self) -> &mut T { &mut self.0 } }
fn one(x: &W<u8>) -> u8 { x.0 } fn bump(x: &mut W<u8>) { x.0 += 1 } fn rc(x: &Rc<u8>) -> usize { Rc::strong_count(x) }
#[derive(Debug, Clone, Copy)] struct E<T>(T);
impl PartialEq<E<u8>> for E<u16> { fn eq(&self, o: &E<u8>) -> bool { println!("16=8"); self.0 == o.0 as u16 } }
impl PartialEq<E<u16>> for E<u16> { fn eq(&self, o: &E<u16>) -> bool { println!("16=16"); self.0 == o.0 } }
impl PartialEq<E<u16>> for E<u8> { fn eq(&self, o: &E<u16>) -> bool { println!("8=16"); self.0 as u16 == o.0 } }
impl PartialEq for E<u8> { fn eq(&self, o: &E<u8>) -> bool { println!("8=8"); self.0 == o.0 } }
impl PartialOrd<E<u8>> for E<u16> { fn partial_cmp(&self, o: &E<u8>) -> Option<std::cmp::Ordering> { println!("ord 16 8"); self.0.partial_cmp(&(o.0 as u16)) } }
impl PartialOrd for E<u16> { fn partial_cmp(&self, o: &E<u16>) -> Option<std::cmp::Ordering> { println!("ord 16 16"); o.0.partial_cmp(&self.0) } }
impl Add<E<u8>> for E<u16> { type Output = E<u32>; fn add(self, o: E<u8>) -> E<u32> { E(self.0 as u32 * 1000 + o.0 as u32) } }
impl Add for E<u16> { type Output = E<u16>; fn add(self, o: Self) -> Self { E(self.0 + o.0) } }
impl From<E<u8>> for E<u16> { fn from(x: E<u8>) -> Self { E(x.0 as u16 + 100) } }
impl From<E<E<u8>>> for E<u8> { fn from(x: E<E<u8>>) -> Self { E(x.0.0 + 50) } }
struct L<T>(Vec<T>); impl Index<E<u8>> for L<u8> { type Output = u8; fn index(&self, i: E<u8>) -> &u8 { &self.0[i.0 as usize] } } impl Index<E<u16>> for L<u8> { type Output = [u8]; fn index(&self, i: E<u16>) -> &[u8] { &self.0[i.0 as usize..] } }
trait Name { fn name(&self) -> String; } impl Name for E<u8> { fn name(&self) -> String { "e8".into() } } impl Name for E<u16> { fn name(&self) -> String { "e16".into() } } impl Name for E<E<u8>> { fn name(&self) -> String { "ee8".into() } } impl<T: Name> Name for Vec<T> { fn name(&self) -> String { format!("[{}]", self.iter().map(|x| x.name()).collect::<String>()) } } impl Name for &E<u8> { fn name(&self) -> String { "&e8".into() } } impl Name for Box<E<u8>> { fn name(&self) -> String { "box e8".into() } } impl Name for Rc<E<u8>> { fn name(&self) -> String { "rc e8".into() } }
fn nm<T: Name>(t: T) -> String { t.name() }
fn main() { asserts();
    let mut w = W(W(5u8)); println!("{}", one(&w)); bump(&mut w); println!("{} {}", one(&w), w.0.0); let r: &W<u8> = &w; println!("{} {}", tn(r), r.0);
    let ww = W(W(W(1u8))); println!("{}", one(&ww)); let k = Rc::new(Rc::new(3u8)); let k2 = (*k).clone(); println!("{} {}", rc(&k), Rc::strong_count(&k)); drop(k2);
    println!("{} {} {} {}", E(1u16) == E(1u8), E(1u16) == E(1u16), E(1u8) == E(1u16), E(1u8) == E(1u8)); println!("{} {}", E(1u16) < E(2u8), E(1u16) < E(2u16));
    println!("{:?} {:?}", E(1u16) + E(2u8), E(1u16) + E(2u16)); let a: E<u16> = E(1u8).into(); let b: E<u8> = E(E(1u8)).into(); let c = E::<u16>::from(E(3u16)); println!("{:?} {:?} {:?}", a, b, c);
    let l = L(vec![1, 2, 3]); println!("{} {:?}", l[E(1u8)], &l[E(1u16)]);
    println!("{} {} {} {} {} {} {}", nm(E(1u8)), nm(E(1u16)), nm(E(E(1u8))), nm(vec![E(1u16)]), nm(&E(1u8)), nm(Box::new(E(1u8))), nm(Rc::new(E(1u8))));
    println!("{} {}", vec![E(1u16)] == vec![E(1u8)], vec![E(1u8), E(2)] == [E(1u16), E(2)]); println!("{:?}", Some(E(1u16)) == Some(E(1u16)));
    println!("{}", vec![E(1u16)].contains(&E(1u16))); let mut v = vec![E(1u8)]; v.extend(vec![E(2u8)].iter().copied()); println!("{:?} {}", v, v.name());
}
fn asserts() { assert_eq!(E(1u16), E(1u8)); assert_eq!(vec![E(1u16)], [E(1u8)]); assert_ne!(vec![E(1u16)], vec![E(2u8)]); println!("{}", vec![vec![E(1u16)]] != vec![vec![E(1u8)]]); println!("{}", [&E(1u16)] == [&E(1u8)]); println!("{}", std::collections::VecDeque::from([E(1u16)]) == vec![E(1u8)]); println!("{}", vec![E(1u16), E(2)].starts_with(&[E(1u16)])); }
