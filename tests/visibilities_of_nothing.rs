macro_rules! s { ($($t:tt)*) => { println!("[{}]", stringify!($($t)*)) } }
macro_rules! v { ($v:vis, $k:tt, $i:ident, $e:expr) => {
 println!("[{}]", stringify!($v)); println!("[{}]", stringify!($v $v)); println!("[{}]", stringify!($v $v $v)); println!("[{}]", stringify!($v $v $v $v)); println!("[{}]", stringify!(a $v b)); println!("[{}]", stringify!(a $v $v b)); println!("[{}]", stringify!(a $v $v $v b)); println!("[{}]", stringify!(a $v, $v b)); println!("[{}]", stringify!(a$v, b)); println!("[{}]", stringify!($k $v $k)); println!("[{}]", stringify!($k$v$k)); println!("[{}]", stringify!($i $v $i)); println!("[{}]", stringify!($i $v, $i)); println!("[{}]", stringify!($e $v $e));
 println!("[{}]", stringify!($v struct $i;)); println!("[{}]", stringify!($v fn f($v x: u8) { $v })); println!("[{}]", stringify!(($v))); println!("[{}]", stringify!(($v $v))); println!("[{}]", stringify!([$v] {$v} {$v $v})); println!("[{}]", stringify!(($v a $v))); println!("[{}]", stringify!((a, $v))); println!("[{}]", stringify!($v, $v, $v)); println!("[{}]", stringify!(,$v,$v,$v,)); println!("[{}]", stringify!(a.$v b)); println!("[{}]", stringify!(a . $v . b)); println!("[{}]", stringify!($v;)); println!("[{}]", stringify!($v $k)); println!("[{}]", stringify!($k $v)); println!("[{}]", stringify!(<$v>)); println!("[{}]", stringify!(&$v a)); println!("[{}]", stringify!($v (x) $v [y])); println!("[{}]", stringify!(x$v(y))); println!("[{}]", stringify!(x$v!(y))); println!("[{}]", stringify!(#$v[y])); println!("[{}]", stringify!($v $e $v)); println!("[{}]", stringify!($v,)); println!("[{}]", stringify!(,$v));
 s!($v); s!($v $v); s!(a $v b); s!(a $v, b); s!($k $v $k); s!(($v) $v);
 println!("--"); } }
macro_rules! r { ($($v:vis $i:ident),*) => { println!("[{}]", stringify!($($v)*)); println!("[{}]", stringify!($($v $i),*)); println!("[{}]", stringify!($($v),*)); println!("[{}]", stringify!($(a $v)*)); } }
macro_rules! n { ($($t:tt)*) => { [$(stringify!($t)),*].len() } }
macro_rules! k { ($a:tt $b:tt $c:ident) => { concat!("two ", stringify!($a$b$c)) }; ($a:tt $b:tt $c:tt x) => { concat!("three ", stringify!($a$b$c)) }; ($a:tt $b:tt $c:vis) => { concat!("end ", stringify!($a, $b, $c;)) }; ($($t:tt)*) => { concat!("more", $("<", stringify!($t), ">"),*) } }
macro_rules! l { ($($t:tt)*) => { stringify!($($t)*) } }
macro_rules! c { ($v:vis, $k:tt) => {
    println!("{} {} {} {}", n!($v), n!($v $v), n!($v $v $v $k $v $v), n!(($v $v) $v));
    println!("{}|{}|{}|{}|{}", k!($v $v x), k!($v $v $v x), k!($v $v), k!($v $v $v), k!($v $v $v $v x $v $v));
    println!("{}|{}|{}|{}", l!($v $v $v), l!($v $k $v $v $k), l!(($v $v) $v {$v}), l!($v aaaaaaaaaaaaaaaaaaaaaaaa $v $v bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb $v $v $v ccccccccccccccccccccc $v $v $v $v ddddddddd $v));
} }
fn main() { c!(, a); c!(, +); c!(pub, a); v!(, +, name, 1 + 2); v!(, a, b, c); v!(, ,, b, c); v!(pub, +, name, 1 + 2); v!(pub(crate), a, b, c); r!(a, b, pub c, d); r!(a); r!(a, b); r!(a, b, c); }
