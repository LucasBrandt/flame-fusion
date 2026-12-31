// A `$v:vis` that is nothing, passed on to other macros: it is one token there, and in the way of all that is not a `$v:vis`.
macro_rules! k {
    (struct $n:ident) => { "word" };
    ($i:ident) => { "ident" };
    ($i:ident $j:ident) => { "two idents" };
    ($a:tt $i:ident) => { "tt ident" };
    ($a:tt $b:tt $i:ident) => { "tt tt ident" };
    ($($t:tt)*) => { "tokens" };
}
macro_rules! e { ($e:expr) => { "expr" }; ($($t:tt)*) => { "tokens" } }
macro_rules! t { ($e:ty) => { "ty" }; ($($t:tt)*) => { "tokens" } }
macro_rules! v { ($v:vis $i:ident) => { concat!("vis ", stringify!($v), ".") }; ($($t:tt)*) => { "tokens" } }
macro_rules! n { () => { 0 }; ($a:tt $($r:tt)*) => { 1 + n!($($r)*) } }
macro_rules! end { () => { "nothing" }; ($a:tt) => { "one" } }
macro_rules! sep { ($($a:tt),*) => { [$(concat!("<", stringify!($a), ">")),*].len() }; ($($t:tt)*) => { 100 } }
macro_rules! opt { ($(pub)? $i:ident) => { "opt" }; ($($t:tt)*) => { "tokens" } }
macro_rules! first { ($a:tt $($r:tt)*) => { concat!("[", stringify!($a), "]", $(stringify!($r)),*) } }
macro_rules! item { ($i:item) => { "item" }; ($($t:tt)*) => { "tokens" } }
macro_rules! again { ($($t:tt)*) => { n!($($t)*) } }
macro_rules! some { ($t:tt $($r:tt)*) => { n!($($r)*) } }
macro_rules! go { ($v:vis, $($r:tt)*) => { println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {}",
    k!($v struct x), k!($v x), k!($v x y), e!($v x), t!($v x), v!($v x), n!($v x $($r)*), end!($v), sep!($v, a), opt!($v x), first!($v x y), item!($v fn f() {}), again!($v x $v y), some!($v x y)) } }
fn main() { more(); go!(,); go!(pub, z); go!(pub(crate),); println!("{}", v!(pub x)); }
macro_rules! s { ($s:stmt) => { "stmt" }; ($($t:tt)*) => { "tokens" } }
macro_rules! b { ($(#[$m:meta])* $v:vis struct $n:ident $(<$t:ident>)? $({ $($fv:vis $f:ident : $ft:ty),* $(,)? })? $(;)?) => { $(#[$m])* $v struct $n { $($($fv $f: $ft),*)? } } }
macro_rules! c { ($(#[$m:meta])* $v:vis struct $n:ident $($rest:tt)*) => { b!($(#[$m])* $v struct $n $($rest)*); } }
macro_rules! d { ($($rest:tt)*) => { c!($($rest)*); } }
d!(#[derive(Debug)] struct One { a: u8, pub b: u8 });
c!(pub struct Two { pub(crate) c: u8, d: u8, });
c!(struct Three;);
macro_rules! g { ($v:vis, $x:ident) => { h!(($v $x) [$v] {a $v}) } }
macro_rules! h { ((struct) [] {a}) => { "nothing" }; (($v:vis $x:ident) [] {a}) => { "half" }; (($v:vis $x:ident) [$w:vis] {a $z:vis}) => { concat!("all ", stringify!([$v] $w), stringify!($v $w), stringify!($v $w a)) } }
#[allow(dead_code)]
fn more() {
    println!("{:?} {} {}", One { a: 1, b: 2 }, g!(, x), g!(pub, x));
    macro_rules! st { ($v:vis,) => { println!("{}", s!($v fn f() {})) } }
    st!(,);
    let _ = (Two { c: 1, d: 2 }, Three {});
}
