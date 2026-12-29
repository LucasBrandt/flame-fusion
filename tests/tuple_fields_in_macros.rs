struct S((i32, (i32, i32)));
macro_rules! f { ($s:expr, $n:tt) => { $s.0.$n }; ($s:expr, $n:tt, $m:tt) => { $s.0.$n.$m } }
macro_rules! g { ($s:expr, $n:tt $($m:tt)+) => { match $s.0.$n.abs() { 1 => 0, x => x + g!($s, $($m)+) } }; ($s:expr, end) => { 5 } }
fn main() { let s = S((7, (8, 9))); println!("{} {} {}", f!(s, 0), f!(s, 1, 1), g!(s, 0 end)); println!("{}", s.0.1.0); }
