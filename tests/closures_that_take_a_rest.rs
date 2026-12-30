struct D(u32);
impl Drop for D { fn drop(&mut self) { print!("d{} ", self.0); } }
fn mk() -> [D; 3] { [D(0), D(1), D(2)] }
fn a(c: i32) { let x = mk(); let f = move || { if c == 1 { let [_, _, _] = x; return 1; } if c == 2 { let [.., _] = x; return 2; } 3 }; print!("{} ", f()); print!("end "); }
fn b(c: i32) { let x = mk(); let f = move || { if c == 1 { let [ref q, ..] = x; return q.0; } 3 }; print!("{} ", f()); print!("end "); }
fn c_(c: i32) { let x = mk(); let f = move || { if c == 1 { let [q, ..] = x; return q.0; } 3 }; print!("{} ", f()); print!("end "); }
fn d(c: i32) { let x = mk(); let f = move || { if c == 1 { let _ = x; return 1; } 3 }; print!("{} ", f()); print!("end "); }
fn e(c: i32) { let x = mk(); let f = move || { if c == 1 { let [q @ .., _] = x; return 1; } 3 }; print!("{} ", f()); print!("end "); }

// An arm that nobody reaches takes nothing.
fn f(c: i32) { match mk() { [.., a] => { let _m = a; } [a @ .., b] if c > 2 => drop((a, b)), [a, ..] => drop(a), } print!("end "); }
fn g(c: i32) { match (mk(), c) { ([_, a, ..], 1) => drop(a), ([a @ .., _], 2) => drop(a), (x, _) if c == 0 => drop(x), _ => print!("no ") } print!("end "); }
fn main() { for c in 0..4 { a(c); println!(); b(c); println!(); c_(c); println!(); d(c); println!(); e(c); println!(); f(c); println!(); g(c); println!(); } }
