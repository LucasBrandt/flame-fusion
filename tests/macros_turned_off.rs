// Macros that a cfg turns off end where their braces do, and take nothing along.
macro_rules! id { ($($t:tt)*) => { $($t)* }; } macro_rules! no { ($($t:tt)*) => { #[cfg(windows)] id! { $($t)* } }; }
macro_rules! nn { ($($t:tt)*) => { #[cfg(not(any(windows)))] id! { $($t)* } nn2! {} }; } macro_rules! nn2 { () => {}; }
#[derive(Debug)] struct A { n: u32, t: () }
impl A { fn a(n: u32) -> Self { { assert!(n > 0); } id! { let t = (); } Self { n, t } } fn b(n: u32) -> Self { no! { let t = 1; } let t = (); Self { n, t } } fn c(n: u32) -> A { nn! { let t = (); } A { n, t } } fn d(n: u32) -> A { nn! { let t = (); } A { n, t: t } } fn e(n: u32) -> A { nn! { let t = (); } Self { n, t: t } } fn f(n: u32) -> A { nn! { let t = 1; } Self { n: t + n, t: () } } }
fn main() {  println!("{:?}", A::a(1)); println!("{:?}", A::b(1)); println!("{:?}", A::c(1)); println!("{:?}", A::d(1)); println!("{:?} {:?}", A::e(1), A::f(1)); }
