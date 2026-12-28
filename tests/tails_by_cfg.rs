#[derive(Debug)] enum N { A(u8), B } struct D(u8); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
macro_rules! nothing { () => {}; }
fn f(u: u8) -> N { let n = { #[cfg(not(feature = "ap"))] { N::A(u) } #[cfg(feature = "ap")] { N::B } }; n }
fn g(u: u8) -> N { #[cfg(not(feature = "ap"))] { N::A(u + 1) } #[cfg(feature = "ap")] { N::B } }
fn h(u: u8) -> N { let n = { #[cfg(feature = "ap")] { N::B } #[cfg(not(feature = "ap"))] if u > 1 { N::A(u) } else { N::B } #[cfg(feature = "ap")] fn no() {} }; n }
fn unit(u: u8) { let x = { if u > 0 { println!("pos") } #[cfg(feature = "ap")] 5 }; println!("{:?}", x); let y = { { D(1); }; #[cfg(feature = "ap")] { 6 } }; println!("{:?}", y); { let _d = D(u); #[cfg(feature = "ap")] return; } println!("end"); }
fn main() { println!("{:?} {:?} {:?} {:?}", f(1), g(2), h(3), h(0)); unit(7); let c = |a: u8| { match a { 1 => N::B, _ => N::A(a) } #[cfg(feature = "ap")] { N::B } }; println!("{:?} {:?}", c(1), c(2)); nothing!(); }
