macro_rules! cfg_if {
    ($(
        if #[cfg($($meta:meta),*)] { $($tokens:tt)* }
    ) else * else {
        $($tokens2:tt)*
    }) => {
        cfg_if! { @__items () ; $( ( ($($meta),*) ($($tokens)*) ), )* ( () ($($tokens2)*) ), }
    };
    (
        if #[cfg($i_met:meta)] { $($i_tokens:tt)* }
        $(
            else if #[cfg($e_met:meta)] { $($e_tokens:tt)* }
        )*
    ) => {
        cfg_if! { @__items () ; ( ($i_met) ($($i_tokens)*) ), $( ( ($e_met) ($($e_tokens)*) ), )* ( () () ), }
    };
    (@__items ($($not:meta,)*) ; ) => {};
    (@__items ($($not:meta,)*) ; ( ($($m:meta),*) ($($tokens:tt)*) ), $($rest:tt)*) => {
        cfg_if! { @__apply cfg(all($($m,)* not(any($($not),*)))), $($tokens)* }
        cfg_if! { @__items ($($not,)* $($m,)*) ; $($rest)* }
    };
    (@__apply $m:meta, $($it:item)*) => { $(#[$m] $it)* };
}
cfg_if! {
    if #[cfg(windows)] { mod primitives; } else { fn a() -> i32 { 4 } }
}
macro_rules! arms {
    ($($v:ident; $b:literal; $i:expr),*) => {
        fn pick(x: &[u8]) -> u32 { match x { $($b => $i,)* _ => cfg_if_none!() } }
    };
}
macro_rules! cfg_if_none { () => { 99 } }
arms!(A; b"V4"; 4, B; b"V6"; 6);
struct lower { x: i32 }
macro_rules! puncts { ($($t:literal pub struct $n:ident/$l:tt #[doc = $u:literal])*) => { $(#[doc = $u] pub struct $n; impl $n { fn t(&self) -> (&str, usize, &str) { ($t, $l, $u) } })* } }
puncts! {
    "_" pub struct Under/1 /// wildcard
    ">>=" pub struct ShrEq/3 /** shift
    more */
}
fn main() {
    thread_local! { pub static R: std::cell::RefCell<i32> = std::cell::RefCell::new(3); }
    println!("{} {} {}", a(), pick(b"V6"), pick(b"x"));
    println!("{} {}", lower { x: 3 }.x, R.with(|r| *r.borrow()));
    println!("{:?} {:?}", Under.t(), ShrEq.t());
}
