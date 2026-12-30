struct D(u32);
impl Drop for D { fn drop(&mut self) { print!("d{} ", self.0); } }
fn mk(k: u32) -> Option<[D; 3]> { if k == 9 { None } else { Some([D(0), D(1), D(2)]) } }
fn a(c: u32) { match mk(c) { Some([D(_), ref x @ ..]) => { print!("{} ", x.len()); } Some([x, y @ ..]) if c == 1 => { drop(x); drop(y); } Some(x) if c == 2 => drop(x), z => drop(z) } print!("end "); }
fn b(c: u32) { match mk(c) { Some([D(_), ref x @ ..]) => { print!("{} ", x.len()); return; } Some([x, y @ ..]) if c == 1 => { drop(x); drop(y); } Some(x) if c == 2 => drop(x), z => drop(z) } print!("end "); }
fn e(c: u32) { match mk(c) { Some([D(_), ref x @ ..]) if c > 5 => { print!("{} ", x.len()); return; } Some([x, y @ ..]) if c == 1 => { drop(x); drop(y); } Some(x) if c == 2 => drop(x), z => drop(z) } print!("end "); }

enum E { A { x: [D; 3], n: u32 }, B([D; 3], u32), C }
fn e_(c: u32) -> E { let m = || mk(0).unwrap(); match c % 3 { 0 => E::A { x: m(), n: c }, 1 => E::B(m(), c), _ => E::C } }
fn f(c: u32) { match e_(c) { E::A { x: [_, ref p, _], .. } => { print!("{} ", p.0); } E::B([ref p, ..], 4) => print!("{} ", p.0), E::A { x: [a, ..], n: 3 } => drop(a), E::B([.., b], 4) => drop(b), E::B([_, b, _], _) => drop(b), E::C => print!("c "), E::B(..) => {} E::A { .. } => {} } print!("end "); }
fn main() { for f in [a, b, e, f] { for c in 0..10 { print!("{c}: "); f(c); println!(); } } }
