macro_rules! cfg_if {
    ($(if #[cfg($meta:meta)] { $($tokens:tt)* }) else * else { $($tokens2:tt)* }) => { cfg_if! { @__items () ; $( ( ($meta) ($($tokens)*) ), )* ( () ($($tokens2)*) ), } };
    (if #[cfg($i_met:meta)] { $($i_tokens:tt)* } $(else if #[cfg($e_met:meta)] { $($e_tokens:tt)* })*) => { cfg_if! { @__items () ; ( ($i_met) ($($i_tokens)*) ), $( ( ($e_met) ($($e_tokens)*) ), )* ( () () ), } };
    (@__items ($($not:meta,)*) ; ) => {};
    (@__items ($($not:meta,)*) ; ( ($($m:meta),*) ($($tokens:tt)*) ), $($rest:tt)*) => { #[cfg(all($($m,)* not(any($($not),*))))] cfg_if! { @__identity $($tokens)* } cfg_if! { @__items ($($not,)* $($m,)*) ; $($rest)* } };
    (@__identity $($tokens:tt)*) => { $($tokens)* };
}
#[derive(Debug)] struct A { n: u32, t: () }
impl A { fn new(n: u32) -> Self { { assert!(n > 0); } cfg_if! { if #[cfg(target_os = "nope")] { let tokens = (); } else if #[cfg(windows)] { let tokens = (); } else { let tokens = (); } } Self { n, t: tokens } } }
fn f() -> u8 { cfg_if! { if #[cfg(unix)] { let x = 5; } else { let x = 6; } } x }
fn g() -> u8 { cfg_if! { if #[cfg(unix)] { return 5; } else { return 6; } } }
fn h() -> u8 { cfg_if! { if #[cfg(unix)] { 5 } else { 6 } } }
fn main() { println!("{:?} {} {} {}", A::new(2), f(), g(), h()); }
