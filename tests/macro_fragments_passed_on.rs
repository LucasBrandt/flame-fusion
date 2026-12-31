// What one macro has matched is that to the next one, too: a `1` that was an `$e:expr` starts no type and is no name, but may be a literal.
#![allow(unused_macros)]

macro_rules! first {
    ($e:expr) => { "expr" };
    ($t:ty) => { "type" };
    ($p:pat) => { "pat" };
    ($s:stmt) => { "stmt" };
    ($($r:tt)*) => { "tokens" };
}
macro_rules! second {
    ($l:literal) => { "literal" };
    ($i:ident) => { "ident" };
    ($t:ty) => { "type" };
    ($e:expr) => { "expr" };
    ($p:pat) => { "pat" };
    ($i:item) => { "item" };
}
macro_rules! third {
    ($l:literal) => { "literal" };
    ($t:ty) => { "type" };
    ($e:expr) => { "expr" };
    ($b:block) => { "block" };
    ($m:meta) => { "meta" };
    ($i:item) => { "item" };
}
macro_rules! count {
    () => { 0 };
    ($a:tt $($r:tt)*) => { 1 + count!($($r)*) };
}
macro_rules! names {
    ($e:expr) => { concat!("expr ", stringify!($e)) };
    ($p:pat) => { concat!("pat ", stringify!($p)) };
    ($p:pat, $($r:tt)*) => { concat!("pat ", stringify!($p), " and ,", $(" ", stringify!($r)),*) };
    ($($r:tt)*) => { concat!("tokens", $(" ", stringify!($r)),*) };
}
macro_rules! stmts {
    ($s:stmt) => { concat!("stmt ", stringify!($s)) };
    ($($r:tt)*) => { concat!("tokens", $(" ", stringify!($r)),*) };
}
macro_rules! by {
    (expr $x:expr) => { all!($x) };
    (ty $x:ty) => { all!($x) };
    (path $x:path) => { all!($x) };
    (pat $x:pat) => { all!($x) };
    (stmt $x:stmt) => { all!($x) };
    (meta $x:meta) => { third!($x) };
    (literal $x:literal) => { all!($x) };
    (block $x:block) => { third!($x) };
    (item $x:item) => { third!($x) };
    (tt $x:tt) => { all!($x) };
}
macro_rules! all {
    ($x:tt) => { (first!($x), second!($x), count!($x), count!($x < b), count!($x::b)) };
}
macro_rules! after {
    (expr $x:expr) => { [names!($x + 1), names!(-$x), names!($x, b), stmts!($x + 1), stmts!($x [b])] };
    (path $x:path) => { [names!($x), names!($x + 1), names!($x, b), stmts!($x { b }), stmts!(-$x { b })] };
}

fn main() {
    println!("{:?} {:?} {:?}", by!(expr 1), by!(expr a), by!(expr a + 1));
    println!("{:?} {:?} {:?}", by!(expr -1), by!(expr (1)), by!(expr { 1 }));
    println!("{:?} {:?} {:?}", by!(ty a), by!(ty &u8), by!(ty Vec<u8>));
    println!("{:?} {:?} {:?}", by!(path a), by!(path a::b), by!(path a<u8>));
    println!("{:?} {:?} {:?}", by!(pat 1), by!(pat a | b), by!(pat _));
    println!("{:?} {:?}", by!(meta a), by!(meta a(b)));
    println!("{:?} {:?}", by!(literal 1), by!(literal "s"));
    println!("{:?} {:?}", by!(block {}), by!(item struct A;));
    println!("{:?} {:?} {:?} {:?}", by!(tt 1), by!(tt a), by!(tt { a }), by!(tt _));
    println!("{:?}", after!(expr a));
    println!("{:?}", after!(expr 2));
    println!("{:?}", after!(expr if a { b }));
    println!("{:?}", after!(expr if a { b } + 1));
    println!("{:?}", after!(path a::b));
    println!("{:?}", after!(path a<u8>));
}
