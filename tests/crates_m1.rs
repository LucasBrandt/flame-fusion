use Option::{self as State, None as Ended, Some as Prog}; use Result::{Err as Bad, Ok as Good};
mod g { pub mod imp { pub fn node_index(i: usize) -> usize { i * 2 } pub struct NI(pub u8); } pub use self::imp::{node_index, NI}; } use g::node_index as n; use g::NI as N;
struct M { s: State<i32> } fn st(m: &M) -> &'static str { match m.s { Ended => "end", Prog(x) if x > 1 => "big", Prog(_) => "prog" } }
fn r(x: i32) -> Result<i32, String> { if x > 0 { Good(x) } else { Bad("neg".into()) } }
fn main() { println!("{} {} {}", st(&M { s: Ended }), st(&M { s: Prog(1) }), st(&M { s: Prog(5) })); let v: Vec<State<i32>> = vec![1, 2].into_iter().map(Prog).collect(); println!("{:?} {:?} {:?}", v, r(1), r(-1)); println!("{} {}", n(7), N(3).0); let f = n; println!("{}", f(1)); if let Good(x) = r(2) { println!("{}", x); } }
