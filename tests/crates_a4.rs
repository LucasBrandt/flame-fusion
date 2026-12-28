std::thread_local! { static TL: std::cell::Cell<i32> = const { std::cell::Cell::new(3) }; }
macro_rules! wrap { ($f:expr) => { ($f)(1) }; }
macro_rules! complete { ($e:expr) => { match $e { Some(v) => v, None => return None } }; }
macro_rules! expect { ($e:expr => $p:pat) => { match $e { $p => true, _ => false } }; }
fn t(a: Option<i32>) -> Option<i32> { let b = complete!(a); Some(b) }
macro_rules! pick { ($($n:ident),+) => { struct Pk<$($n),+>($($n),+); impl<$($n: Copy + Into<i64>),+> Pk<$($n),+> { #[allow(non_snake_case)] fn sum(&mut self) -> i64 { let Pk($(ref mut $n,)*) = *self; 0 $(+ (*$n).into())* } } }; }
pick!(X, Y);
struct S { t: (i32, u8) }
impl S { #[allow(non_snake_case)] fn m(&mut self) -> i64 { let (ref mut A, ref mut B) = self.t; *A += 1; *B += 1; *A as i64 + *B as i64 } }
fn main() { TL.with(|a| println!("{}", a.get())); println!("{:?} {:?} {:?}", wrap!(|a| ..a), wrap!(|a| a..), wrap!(|a| ..=a)); println!("{:?} {}", t(None), expect!(Some(1) => Some(1))); println!("{} {}", Pk(1i32, 2u8).sum(), S { t: (1, 2) }.m()); }
