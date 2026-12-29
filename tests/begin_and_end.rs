const BEGIN: u32 = 1; const END: u32 = 5; static END2: u32 = END;
mod m { pub const END: u32 = 7; pub struct Q; impl Q { pub const END: u32 = 9; pub const BEGIN: u32 = 8; } }
macro_rules! a { ($($b:ident),*; $m:ident; $($e:ident),*) => { stringify!($($b,)* $m $(,$e)*) } }
macro_rules! b { ($($b:expr);*) => { stringify!($($b;)*) } }
macro_rules! c { ($($b:ident $c:tt)*) => { stringify!([$($b $c)*]) } }
fn main() { println!("{} {} {} {} {}", BEGIN, END, END2, m::END, m::Q::END + m::Q::BEGIN); match 3 { BEGIN..=END => println!("in"), _ => {} }
  println!("{}|{}|{}", a!(a, b; c; d, e), b!(1+2; x), c!(x + y -)); }
