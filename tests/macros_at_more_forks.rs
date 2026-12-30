macro_rules! a { ($(a)* a b) => { "a" }; ($($t:tt)*) => { "a2" } }
macro_rules! b { ($(x $($y:ident)? ;)* x : z) => { concat!("n", $($(stringify!($y),)? ";",)*) }; ($($t:tt)*) => { "n2" } }
macro_rules! c { ($(a $(b)?)* b c) => { "c" }; ($($t:tt)*) => { "c2" } }
macro_rules! d { ($(, $p:ident $(,)?)*) => { concat!($(stringify!($p), "|",)*) } }
macro_rules! e { ($($x:ident),* , ; $y:ident) => { concat!($(stringify!($x), "|",)* stringify!($y)) }; ($($t:tt)*) => { "e2" } }
macro_rules! f { ($(a , b)* a , c) => { "f" }; ($($t:tt)*) => { "f2" } }
macro_rules! g { ($(a $n:literal)* a : $m:literal) => { concat!($($n, ",",)* ":", $m) } }
macro_rules! h { ($($(a)+ b)* a a c) => { "h" }; ($($t:tt)*) => { "h2" } }
macro_rules! i { ({ $($k:ident : $v:tt),* $(, .. $r:ident)? }) => { concat!($(stringify!($k), stringify!($v),)* $("..", stringify!($r))?) } }
macro_rules! j { ($(+)? $($n:literal)+ , + $e:expr) => { concat!($($n,)+ stringify!($e)) } }
macro_rules! k { ($($a:ident),+ ; $($b:ident),+ ;) => { "k1" }; ($($a:ident);+ ;) => { "k2" } }
macro_rules! l { ($(# $a:ident)* # [ $b:ident ]) => { concat!($(stringify!($a),)* "[", stringify!($b), "]") } }
fn main() {
  println!("{} {} {} {}", a!(a a a b), a!(a b), a!(b), a!(a a)); println!("{} {}", b!(x p; x; x : z), b!(q)); println!("{} {}", c!(a b a b c), c!(a b c)); println!("{} {}", d!(, a, , b, c), d!());
  println!("{} {}", e!(a, b, ; c), e!(a, b ; c)); println!("{} {}", f!(a, b a, b a, c), f!(a, b)); println!("{} {}", g!(a 1 a 2 a : 3), g!(a : 1)); println!("{} {}", h!(a b a a b a a c), h!(a a c));
  println!("{} {} {}", i!({ a: 1, b: (2), .. c }), i!({ a: 1 }), i!({ })); println!("{} {}", j!(+ 1 2 , + 3 * x), j!(1, + y)); println!("{} {}", k!(a, b; c;), k!(a; b;)); println!("{} {}", l!(#a #b #[c]), l!(#[d]));
}
