// The text of a fragment is that of the tokens rustc keeps for it: attributes twice, or the comma after it, and a space where
// a fragment in a fragment ends. And a `$s:stmt` is a statement without a semicolon, too.
#![allow(warnings)]

macro_rules! e { ($x:expr) => { stringify!($x) }; ($x:expr , $($r:tt)*) => { concat!(stringify!($x), " ## ", stringify!($($r)*)) }; }
macro_rules! s { ($x:stmt) => { stringify!($x) }; ($x:stmt ; $($r:tt)*) => { concat!(stringify!($x), " ## ", stringify!($($r)*)) }; ($($r:tt)*) => { "none" }; }
macro_rules! l { ($x:literal) => { stringify!($x) }; ($($r:tt)*) => { "none" }; }
macro_rules! p { ($x:pat_param) => { stringify!($x) }; ($($r:tt)*) => { "none" }; }
macro_rules! m { ($x:meta) => { stringify!($x) }; }
macro_rules! of_path { ($p:path) => { [e!($p (b)), e!(- $p (b)), s!($p (b)), m!($p (b)), e!($p), e!(#[z] $p (b), 1)] }; }
macro_rules! of_expr { ($p:expr) => { [e!($p (b)), s!($p.b), e!(#[z] $p), e!(#[z] $p, 1), e!(#[z] $p (b), 1), s!(#[allow(z)] $p), s!($p)] }; }
macro_rules! of_stmt { ($p:stmt) => { [s!($p), s!(#[z] $p), s!(#[allow(z)] $p), s!(#[z] $p & 1)] }; }
macro_rules! of_item { ($p:item) => { [s!($p), s!(#[z] $p), s!($p;)] }; }
macro_rules! of_number { ($p:expr) => { [l!($p), l!(- $p), e!($p)] }; }

macro_rules! run { ($s:stmt; $($rest:tt)*) => { $s run!($($rest)*); }; () => { println!("over") }; }
macro_rules! twice { ($s:stmt) => { $s $s (1, 2); -3; }; }
macro_rules! last { ($s:stmt) => { { $s } }; }
macro_rules! arg { ($e:expr) => { f($e, 1) }; }

fn f(a: i32, b: i32) -> i32 {
    println!("f({a}, {b})");
    a + b
}

fn g(a: i32) {
    println!("g({a})");
}

fn main() {
    println!("{:?}", [e!(#[a] x, 1), e!(#[a] f(1), 1), e!(#[a] x + 1, 1), e!(#[allow(b)] x, 1), e!(#[a] x), e!(#[rustfmt::skip] [1, 2], 1), e!(#[inline] #[a] -1, 1)]);
    println!("{:?}", [s!(#[a] x; 1), s!(#[a] m!(); 1), s!(#[a] m! { a }; 1), s!(#[a] { x }; 1), s!(#[a] let y = 1; 1), s!(#[a] x.f(); 1), s!(#[a] (x).f(); 1), s!(#[a] fn f() {})]);
    println!("{:?}", [s!(#[allow(b)] x), s!(#[allow(b)] x + 1), s!(#[allow(b)] m!()), s!(#[allow(b)] 1; 1), s!(#[allow(b)] let y = 1), s!(#[derive(b)] 1; 1), s!(/** d */ x)]);
    println!("{:?}", of_path!(a::b));
    println!("{:?}", of_path!(a));
    println!("{:?}", of_expr!(a + b));
    println!("{:?}", of_expr!(1));
    println!("{:?}", of_stmt!(#[allow(b)] 1));
    println!("{:?}", of_stmt!(x + 1));
    println!("{:?}", of_stmt!(;));
    println!("{:?}", of_item!(m!();));
    println!("{:?}", of_item!(#[inline] fn f() {}));
    println!("{:?}", of_number!(1));
    println!("{:?}", of_number!(#[inline] 2u8));
    println!("{:?}", [e!(false (a)), e!(if ! (x) {}), e!(/** d */x), p!(a::B ! (c)), p!(<T as X>::C), s!(a..{} <), s!(a..!{} [1]), s!(&{} (1)), s!(x.f ::), s!(x.f :: a), s!(x.f::<a>())]);

    let mut n = 0;
    run! { let a = 1; g(a); n = a + 1; if n > 1 { g(n) }; loop { break }; let b = [n]; g(b[0]); }
    twice!(g(4));
    twice!(n += 1);
    println!("{n} {}", last!(n * 2));
    println!("{}", arg!((3, 4).0));
}
