use std::hash::*; use std::mem::discriminant;
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)] #[repr(u8)] enum E { A(i32) = 9, B { x: i32 } = 3, C = !0, D() = 1 }
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)] #[repr(i8)] enum F { A = 1 << 7, B, C = 5, D }
fn h<T: Hash>(t: &T) -> u64 { let mut s = std::collections::hash_map::DefaultHasher::new(); t.hash(&mut s); s.finish() }
fn main() { let mut v = vec![E::A(1), E::B { x: 2 }, E::C, E::D(), E::A(0)]; v.sort(); println!("{v:?}"); for x in &v { println!("{} {}", h(x), discriminant(x) == discriminant(&E::A(7))); }
 let mut w = [F::D, F::C, F::B, F::A]; w.sort(); println!("{w:?} {:?}", w.map(|x| (x as i8, x as u8, x as i64))); println!("{}", h(&F::A)); println!("{}", E::A(1) > E::B { x: 9 }); }
