// Which rule of a macro is taken goes by what can start a fragment and by where it ends, whether or not that means anything.
#![allow(unused_macros)]

macro_rules! ty {
    ($t:ty) => { concat!("type ", stringify!($t)) };
    ($t:ty = $($r:tt)*) => { concat!("type ", stringify!($t), " and =", $(" ", stringify!($r)),*) };
    ($t:ty : $($r:tt)*) => { concat!("type ", stringify!($t), " and :", $(" ", stringify!($r)),*) };
    ($($r:tt)*) => { concat!("tokens", $(" ", stringify!($r)),*) };
}
macro_rules! path {
    ($t:path) => { concat!("path ", stringify!($t)) };
    ($t:path : $($r:tt)*) => { concat!("path ", stringify!($t), " and :", $(" ", stringify!($r)),*) };
    ($($r:tt)*) => { concat!("tokens", $(" ", stringify!($r)),*) };
}
macro_rules! expr {
    ($t:expr) => { concat!("expr ", stringify!($t)) };
    ($t:expr, $($r:tt)*) => { concat!("expr ", stringify!($t), " and ,", $(" ", stringify!($r)),*) };
    ($($r:tt)*) => { concat!("tokens", $(" ", stringify!($r)),*) };
}
macro_rules! pat {
    ($t:pat) => { concat!("pat ", stringify!($t)) };
    ($t:pat if $($r:tt)*) => { concat!("pat ", stringify!($t), " and if", $(" ", stringify!($r)),*) };
    ($($r:tt)*) => { concat!("tokens", $(" ", stringify!($r)),*) };
}
macro_rules! stmt {
    ($t:stmt) => { concat!("stmt ", stringify!($t)) };
    ($t:stmt ; $($r:tt)*) => { concat!("stmt ", stringify!($t), " and ;", $(" ", stringify!($r)),*) };
    ($($r:tt)*) => { concat!("tokens", $(" ", stringify!($r)),*) };
}
macro_rules! rest {
    ($k:ident $($r:tt)*) => { rest!(@ $k $($r)*) };
    (@ meta $t:meta $($r:tt)*) => { concat!("meta ", stringify!($t), " and", $(" ", stringify!($r)),*) };
    (@ literal $t:literal $($r:tt)*) => { concat!("literal ", stringify!($t), " and", $(" ", stringify!($r)),*) };
    (@ item $t:item $($r:tt)*) => { concat!("item ", stringify!($t), " and", $(" ", stringify!($r)),*) };
    (@ block $t:block $($r:tt)*) => { concat!("block ", stringify!($t), " and", $(" ", stringify!($r)),*) };
    (@ $($r:tt)*) => { concat!("tokens", $(" ", stringify!($r)),*) };
}
// Not even nothing is a visibility at the end.
macro_rules! vis {
    ($v:vis) => { concat!("vis [", stringify!($v), "]") };
    ($v:vis, $($r:tt)*) => { concat!("vis [", stringify!($v), "] and ,", $(" ", stringify!($r)),*) };
    ($v:vis ($($r:tt)*)) => { concat!("vis [", stringify!($v), "] and ()", $(" ", stringify!($r)),*) };
    ([$v:vis]) => { "vis in brackets" };
    ($($r:tt)*) => { concat!("tokens", $(" ", stringify!($r)),*) };
}

// What people write: is it a call, a sum, a name?
macro_rules! what {
    ($t:ty) => { "a type" };
    ($f:ident ( $($a:tt)* )) => { "a call" };
    ($a:ident + $b:ident) => { "a sum" };
    ($($r:tt)*) => { "something else" };
}

fn main() {
    println!("{}", ty!(Some(u8)));
    println!("{}", ty!(Fn(u8) -> a::B<u8>));
    println!("{}", ty!(a(u8)::b));
    println!("{}", ty!(Vec::<u8>(u8)));
    println!("{}", ty!(a + b));
    println!("{}", ty!(a += b));
    println!("{}", ty!(a: b));
    println!("{}", ty!(a::b:c));
    println!("{}", ty!((a) + b));
    println!("{}", ty!(&a = b));
    println!("{}", ty!('a + Send = x));
    println!("{}", ty!(m!(a) = 1));
    println!("{}", ty!(<A as B>::C(u8)));
    println!("{}", ty!(Vec<Vec<u8>>= 1));
    println!("{}", ty!(Vec<Vec<u8>> x >> y));
    println!("{}", ty!(await));
    println!("{}", ty!(continue));
    println!("{}", ty!(Vec<Item<'a> = u8, Of<u8>: Show + Clone, Is<>: Tr>));
    println!("{} {} {}", what!(Some(u8)), what!(a + b), what!(a - b));

    println!("{}", path!(a::b:c));
    println!("{}", path!(<A>::B));
    println!("{}", path!(a + b));
    println!("{}", path!(a! ()));
    println!("{}", path!(Fn(u8) -> u8 : u8));
    println!("{}", path!(a::{ b }));

    println!("{}", expr!(dyn));
    println!("{}", expr!(await));
    println!("{}", expr!(a.., b));
    println!("{}", expr!(a..in));
    println!("{}", expr!(return where));
    println!("{}", expr!(-#[a] b));

    println!("{}", pat!(a..));
    println!("{}", pat!(a .. if b));
    println!("{}", pat!(..=));
    println!("{}", pat!(1..A { x }));
    println!("{}", pat!(ref a { x }));
    println!("{}", pat!(a @ .. if b));
    println!("{}", pat!(a | b if c));

    println!("{}", stmt!(_));
    println!("{}", stmt!(#[a] let x = 1; y));
    println!("{}", stmt!(let () else >>));
    println!("{}", stmt!(m! { a } - 1));
    println!("{}", stmt!(m!(a) - 1));
    println!("{}", stmt!(if a { b } [c]));
    println!("{}", stmt!(#[a] pub fn f() {}));
    println!("{}", stmt!(!if a { b } else { c } [0]));
    println!("{}", stmt!(!(if a { b } else { c }) [0]));
    println!("{}", stmt!(-&mut loop {} (0)));
    println!("{}", stmt!(!unsafe { a }.f() + 1));
    println!("{}", expr!(!if a { b } else { c } [0]));

    println!("{}", rest!(meta a b));
    println!("{}", rest!(meta ::a::b = 1 + 2, c));
    println!("{}", rest!(meta unsafe(a) [b]));
    println!("{}", rest!(meta a(b) (c)));
    println!("{}", rest!(meta "a"));
    println!("{}", rest!(literal -1 - 2));
    println!("{}", rest!(literal -"s" + 1));
    println!("{}", rest!(item m! {} ;));
    println!("{}", rest!(item macro_rules! x { () => {} } ;));
    println!("{}", rest!(block unsafe {}));

    println!("{} {} {} {}", vis!(), vis!([]), vis!([pub]), vis!(1));
    println!("{} {}", vis!(,), vis!(pub, a));
    println!("{} {}", vis!(pub(crate)), vis!(pub (crate::a)));
    println!("{} {}", vis!(pub (self, a)), vis!(pub(in a) (b)));
}
