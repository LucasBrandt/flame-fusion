// macros whose repetitions need a look ahead
macro_rules! a { ($($x:ident),* , last) => { "a1" }; ($($t:tt)*) => { "a2" } }
macro_rules! b { ($($x:ident)* ; $($y:ident)*) => { concat!($(stringify!($x), "|",)* ";", $(stringify!($y), "|",)*) } }
macro_rules! c { ($(a $x:ident)* a 1) => { concat!($(stringify!($x),)*) } }
macro_rules! d { ($($k:ident : $v:literal),+ $(,)?) => { concat!($(stringify!($k), $v,)+) } }
macro_rules! e { ($(+)* +) => { "e" }; ($($t:tt)*) => { "e2" } }
macro_rules! f { ($($a:literal)? $b:literal) => { "f1" }; ($($t:tt)*) => { "f2" } }
macro_rules! h { ($(#[$m:meta])* $(#)? $n:ident) => { stringify!($n) }; }
macro_rules! i { ($($(#[$m:meta])* $n:ident),*) => { concat!($(stringify!($n), ",",)*) }; }
macro_rules! j { ($($a:tt)* ) => { "j" }; }
macro_rules! k { ($($a:tt),* ; $b:tt) => { "k1" }; ($($a:tt);* , $b:tt) => { "k2" }; ($($t:tt)*) => { "k3" } }
macro_rules! m { ($($($a:ident)+),* ; ) => { concat!($($(stringify!($a),)+ ",",)*) } }
macro_rules! o { ($($a:ident)? $(: $b:ident)? $($c:literal)?) => { concat!($(stringify!($a),)? "/", $(stringify!($b),)? "/", $($c,)?) } }
macro_rules! p { ($(a b)* $(a c)*) => { "p" } }
macro_rules! q { ($(a $(b)?)* a b c) => { "q1" }; ($($t:tt)*) => { "q2" } }
macro_rules! r { ([$($a:tt)*] $($b:tt)*) => { concat!($(stringify!($a),)* "-", $(stringify!($b),)*) } }
macro_rules! s { ($(let $n:ident = $e:expr;)* $r:expr) => { { $(let $n = $e;)* $r } } }
macro_rules! t { ($($e:expr),* ; $($f:expr),* $(,)?) => { [$($e),*, $($f),*] } }
macro_rules! u { ($($a:ident),* ; ..) => { "u1" }; ($($a:ident),* , ..) => { "u2" }; ($($a:ident),* $(,)?) => { "u3" } }
fn main() {
  println!("{} {} {}", a!(x, y), a!(1 2), a!());
  println!("{} {} {}", b!(x y; z), b!(;), b!(x;));
  println!("{} {}", c!(a x a y a 1), c!(a 1)); println!("{} {}", d!(a: 1, b: 2,), d!(a: 1)); println!("{} {} {}", e!(-), f!(), f!(x));
  println!("{}", h!(#[a] #[b(c)] n)); println!("{}", i!(#[a] x, y, #[b] #[c] z)); println!("{} {} {} {}", k!(a, b ; c), k!(a; b), k!(a), k!(a ; b , c));
  println!("{} {}", m!(a b, c;), m!(;));
  println!("{} {} {}", o!(a: b 1), o!(: b), o!(1)); println!("{} {}", p!(a b a b), p!()); println!("{} {}", q!(a a b a b c), q!(a b));
  println!("{}", r!([a b] c d)); println!("{}", s!(let x = 1; let y = x + 1; x + y)); println!("{:?}", t!(1, 2; 3, 4,)); println!("{} {} {}", u!(a, b; ..), u!(a, b), u!(a, b,));
}
