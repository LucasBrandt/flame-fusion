macro_rules! k { (x $v:vis) => { concat!("[", stringify!($v), "]") }; (x $v:vis , $($r:tt)*) => { concat!("comma ", stringify!($v)) }; (x $($r:tt)*) => { concat!("no ", $(stringify!($r)),*) } }
macro_rules! f { ($v:vis $(, $($r:tt)*)?) => { "vis" }; ($($r:tt)*) => { "none" } }
macro_rules! o { ($(a $v:vis),*) => { "list" }; ($($r:tt)*) => { "none" } }
macro_rules! g { (($v:vis) $($r:tt)*) => { "vis" }; ($($r:tt)*) => { "none" } }
macro_rules! t { ($($t:tt)*) => { $(println!("{} {}", stringify!($t), f!($t));)* } }
macro_rules! q { ($i:ident $e:expr, $e2:expr, $t:ty, $l:literal, $lf:lifetime, $b:block, $p:pat, $pa:path, $v:vis, $w:vis, $k:tt, $s:stmt, $it:item) => {
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {}", f!($i), f!($e), f!($e2), f!($t), f!($l), f!($lf), f!($b), f!($p), f!($pa), f!($v), f!($w), f!($k), f!($s)); println!("{}", f!($it));
} }
fn main() {
    println!("{} {} {} {} {}", k!(x), k!(x pub), k!(x,), k!(x pub,), k!(x;));
    println!("{} {} {} {}", f!(), g!(()), g!((pub)), g!((pub) x));
    println!("{} {} {} {} {}", o!(), o!(a), o!(a pub), o!(a, a), o!(a pub, a pub));
    t!(a pub fn r#fn _ self Self crate super dyn impl for unsafe extern where as if true 'a 1 "s" 'c' b"x" , ; : :: . .. ... ..= -> => = == != < <= > << >> <- + - * / % & && | || ! ? # ~ @ $ ^ += (a) [b] {c} () {});
    q!(i 1 + 2, 3, u8, 5, 'a, {1}, _, a::b, , pub, ;, let x = 1, fn x() {});
    q!(i a, -3, &u8, -5, 'a, {1}, 1..=2, b, pub(crate), , +, x, pub fn x() {});
}
