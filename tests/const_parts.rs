const WS: (u8, u8) = (b' ', b'\t');
struct Lim { lo: usize, hi: usize }
const L: Lim = Lim { lo: 2, hi: 3 };
const SIZES: [usize; 3] = [1, 4, L.hi];
struct T; impl T { const P: (usize, i8) = (5, -3); }
#[repr(u8)] #[derive(Debug, Clone, Copy)] enum K { Dot = b'.', Ws = WS.0, Tab = WS.1, Next }
#[derive(Debug, Clone, Copy)] enum S { A = T::P.1 as isize, B }
fn main() { let a = [0u8; SIZES[1]]; let b = [1u8; L.lo + SIZES[2]]; let c = [2u8; T::P.0]; println!("{} {} {}", a.len(), b.len(), c.len()); println!("{} {} {} {} {} {}", K::Dot as u8, K::Ws as u8, K::Tab as u8, K::Next as u8, S::A as i32, S::B as i32); }
