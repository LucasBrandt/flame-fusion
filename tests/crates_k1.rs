macro_rules! decl { ($(#[$outer:meta])* $vis:vis struct $N:ident) => { $(#[$outer])* $vis struct $N(u8); }; }
macro_rules! bf { ($(#[$outer:meta])* $vis:vis struct $N:ident: $T:ty { $(const $F:ident = $v:expr;)* }) => { decl! { $(#[$outer])* $vis struct $N } impl $N { $(pub const $F: $T = $v;)* } }; }
bf! { #[doc = "x"] #[derive(Debug, Clone)] pub struct A: u8 { const X = 1; const Y = 1 << 1; } }
bf! { #[derive(Debug)] struct B: u8 { const Z = 3; } }
fn main() { println!("{:?} {} {} {:?} {}", A(1).clone(), A::X, A::Y, B(2), B::Z); }
