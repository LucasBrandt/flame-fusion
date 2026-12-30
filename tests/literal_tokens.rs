// Which literals are one token, and which are the same to a macro; `x.0. 1`, where `0.` is read first.
macro_rules! c { () => { 0 }; ($a:tt $($r:tt)*) => { 1 + c!($($r)*) } }
macro_rules! s { ($($t:tt)*) => { println!("{} [{}]", c!($($t)*), [$(stringify!($t)),*].join(" ")) } }
macro_rules! ex { ($e:expr) => { println!("{} = {:?}", stringify!($e), $e) } }
macro_rules! field { ($x:ident $n:tt) => { $x.0.$n }; ($x:ident $n:tt $m:tt) => { $x.0.$n.$m } }
macro_rules! lit { ("w") => { "plain" }; ("w"suf) => { "suffixed" }; ($l:literal) => { stringify!($l) }; ($($t:tt)*) => { "none" } }
struct P { a: (i32, (u8, u16)) }
impl P { fn t(&self) -> &(i32, (u8, u16)) { &self.a } }
fn main() { more();
    s!(a.0. 1); s!("w"suf 'c'x b"b"y b'c'z r"r"w r#"r"#w c"q"v "w" suf); s!(x.0.a x.0.  a x.0 . 1 x.0.1. 2 x.0./**/1); s!(1. 2 1.. 3 1.a);
    let x = ((1i32, (2, 3)), 4i32); let p = P { a: (5, (6, 7)) };
    println!("{} {} {} {}", x.0. 0, x.0. 1 .0, x.0 . 1. 1, x.0.
        0);
    println!("{} {} {}", field!(x 0), field!(x 1 1), x.0. 1.0);
    ex!(x.0. 0); ex!(x.0.1. 1); ex!(p.a.1. 0); ex!(p.t().1. 1 as i32 + 1); ex!((x.0).0. max(3)); ex!(x.1. pow(2));
    println!("{} {} {} {}", lit!("w"), lit!("w"suf), lit!("v"suf), lit!('a'));
}
macro_rules! num { (1) => { "1" }; (1u8) => { "1u8" }; (0x1) => { "0x1" }; (1.0) => { "1.0" }; (1.00) => { "1.00" }; (1.) => { "1." }; ('A') => { "A" }; ('\x41') => { "x41" }; ("a") => { "a" }; (r"a") => { "ra" }; (b"a") => { "ba" }; (-1) => { "-1" }; (1_) => { "1_" }; (1e3) => { "1e3" }; (1E3) => { "1E3" }; ($($t:tt)*) => { "none" } }
#[test] fn t() {}
pub fn more() { println!("{:?}", [num!(1), num!(1u8), num!(0x1), num!(1.0), num!(1.00), num!(1.), num!('A'), num!('\x41'), num!("a"), num!(r"a"), num!(b"a"), num!(-1), num!(1_), num!(1e3), num!(1E3), num!(01), num!(0b1), num!(c"a"), num!(r#"a"#), num!(65), num!(b'A')]); }
