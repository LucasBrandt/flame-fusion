macro_rules! one { ($($t:tt)*) => { $($t)* } }
fn a() -> i32 { #[cfg(windows)] one! { let _x = 1; } 7 } fn b() -> i32 { #[cfg(unix)] one! { let _x = 1; } 7 } fn c() -> i32 { #[cfg(windows)] { println!("w"); } 7 } fn d() -> i32 { #[cfg(windows)] if true { println!("w"); } 7 }
fn e() -> i32 { #[cfg(windows)] fn x() {} 7 } fn f() -> i32 { #[cfg(windows)] println!("w"); 7 } fn g() -> i32 { #[cfg(windows)] for _ in 0..2 { println!("w"); } #[cfg(windows)] match 1 { 1 => {} _ => {} } #[cfg(windows)] if true { } else if false { } else { } #[cfg(windows)] unsafe { } #[cfg(windows)] loop { } #[cfg(windows)] 'a: while true { break 'a; } 7 }
fn h() -> i32 { #[cfg(windows)] let x = if true { 1 } else { 2 }; #[cfg(windows)] struct S { a: i32 } #[cfg(windows)] macro_rules! q { () => {} } #[cfg(windows)] const A: [i32; 2] = { [1, 2] }; 7 } fn i() -> i32 { #[cfg(windows)] match 1 { _ => 1 }.min(2); 7 }
fn main() { println!("{} {} {} {} {} {} {} {} {}", a(), b(), c(), d(), e(), f(), g(), h(), i()); }
