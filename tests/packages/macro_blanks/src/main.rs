use pm::*;
trait Shown { const TEXT: &'static str; }
macro_rules! count { ($($t:tt)*) => { [$(stringify!($t)),*].len() } }
macro_rules! v { ($v:vis, $k:tt, $e:expr) => {
    println!("{}", texts!($v)); println!("{}", texts!($v $v)); println!("{}", texts!($v $v $v)); println!("{}", texts!(a $v b)); println!("{}", texts!(a $v $v b));
    println!("{}", texts!(a $v, $v b)); println!("{}", texts!($k $v $k)); println!("{}", texts!($k$v)); println!("{}", texts!($e $v $e)); println!("{}", texts!($v $e $v));
    println!("{}", texts!($v struct A { $v a: u8, $v b: u8 })); println!("{}", texts!(($v) [$v $v] {$v} { $v })); println!("{}", texts!(a.$v b . $v . $v;)); println!("{}", texts!(<$v> &$v =));
    println!("{}", stringify!($v a $v $v b)); println!("{}", same!(stringify!($v a $v $v b $v $v)));
    println!("{} {}", same!(count!($v a $v $v b $v)), count!($v a $v $v b $v));
    println!("{}", anew!(stringify!($v a, b)));
} }
macro_rules! d { ($v:vis, $w:vis,) => { #[derive(Show)] $v struct T { $v a: u8, $w b: u8 } } }
macro_rules! a { ($v:vis, $w:vis,) => { #[attr($v x $v $v)] $v struct U { $v a: u8, $w b: u8 } } }
macro_rules! passed { ($v:vis, $w:vis,) => { made!($v struct T { $v a: u8, $w b: u8 }); } }
macro_rules! made { ($i:item) => { #[derive(Show)] $i } }
macro_rules! taken { ($v:vis, $w:vis,) => { fields!($v struct T { $v a: u8, $w b: u8 }); } }
macro_rules! fields { ($v:vis struct $n:ident { $($w:vis $f:ident: $t:ty),* }) => { #[derive(Show)] $v struct $n { $($w $f: $t),* } } }
macro_rules! trees { ($v:vis, $w:vis,) => { each!($v struct T { $v a: u8, $w $w b: u8 }); } }
macro_rules! each { ($($t:tt)*) => { println!("{}", texts!($($t)*)); println!("{}", texts!($($t $t)*)); same!(println!("{}", stringify!($($t)* $($t);*))); anew!(println!("{}", stringify!($($t)*))); } }
macro_rules! types { ($v:vis, $t:ty, $e:expr, $i:ident) => { typed!($v $t, $e, $i); } }
macro_rules! typed { ($v:vis $t:ty, $e:expr, $i:ident) => { #[derive(Show)] $v struct T { $v a: $t, b: [$t; $e], $i: u8 } #[attr($t, $e, $i)] $v struct U { $v a: $t, b: [u8; $e], $i: u8 } println!("{}", texts!($v $t $e $i $t)); } }
macro_rules! more { ($i:item, $b:block, $p:pat, $s:stmt, $m:meta, $l:literal, $q:path, $n:lifetime) => { again!($i, $b, $p, $s, $m, $l, $q, $n, $i $b $p $s $m $l $q $n); } }
macro_rules! again { ($i:item, $b:block, $p:pat, $s:stmt, $m:meta, $l:literal, $q:path, $n:lifetime, $($t:tt)*) => { println!("{}", texts!($i $b $p $s $m $l $q $n)); println!("{}", texts!($($t)*)); #[attr($m, $q)] $i } }
mod three { use super::*; passed!(,,); pub fn f() { println!("{} {}", T::TEXT, T { a: 1, b: 2 }.b); } }
mod four { use super::*; taken!(,,); pub fn f() { println!("{} {}", T::TEXT, T { a: 1, b: 2 }.b); } }
mod five { use super::*; taken!(pub, ,); pub fn f() { println!("{} {}", T::TEXT, T { a: 1, b: 2 }.b); } }
mod one { use super::*; d!(,,); a!(,,); pub fn f() { println!("{}\n{}", T::TEXT, ATTR); let _ = (T { a: 1, b: 2 }.a, U { a: 1, b: 2 }.b); } }
mod two { use super::*; d!(pub, pub(crate),); a!(pub(super),,); pub fn f() { println!("{}\n{}", T::TEXT, ATTR); } }
fn main() {
    v!(, a, 1 + 2);
    v!(, +, x);
    v!(pub, a, (1));
    { types!(, u8, 1, k); println!("{}\n{}", T::TEXT, ATTR); let _ = (T { a: 1, b: [1], k: 2 }.k, U { a: 1, b: [2], k: 3 }.k); }
    { types!(pub, Vec<u8>, 1 + 1, k); println!("{}\n{}", T::TEXT, ATTR); }
    { more!(struct I;, { 1 }, _, let x = 1, inline, 5, a::b, 'a); println!("{}", ATTR); let _ = I; }
    { more!(fn f() {}, {}, Some(1), 5, doc = "x", "s", Vec::<u8>, 'a); println!("{}", ATTR); f(); }
    one::f(); two::f(); three::f(); four::f(); five::f(); trees!(,,); trees!(pub,,);
    println!("{}", text!(a  b));
}
