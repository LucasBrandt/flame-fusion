macro_rules! cfg_if { ($(if #[cfg($m:meta)] { $($t:tt)* }) else * else { $($e:tt)* }) => { cfg_if! { @__items () ; $(( ($m) ($($t)*) ),)* ( () ($($e)*) ), } }; (if #[cfg($i:meta)] { $($t:tt)* }) => { cfg_if! { @__items () ; ( ($i) ($($t)*) ), } };
 (@__items ($($not:meta,)*) ; ) => {}; (@__items ($($not:meta,)*) ; ( ($($m:meta),*) ($($t:tt)*) ), $($rest:tt)*) => { #[cfg(all($($m,)* not(any($($not),*))))] cfg_if! { @__identity $($t)* } cfg_if! { @__items ($($not,)* $($m,)*) ; $($rest)* } }; (@__identity $($t:tt)*) => { $($t)* } }
#[derive(Debug)] struct S { a: i32 }
impl S { fn n() -> Self { let q = 1; cfg_if! { if #[cfg(any(target_arch = "x86"))] { let _x = 1; } else { let _x = 2; } } Self { a: q } } }
fn f() -> i32 { cfg_if! { if #[cfg(unix)] { println!("u"); } else { println!("o"); } } 7 } fn g() -> Option<i32> { cfg_if! { if #[cfg(unix)] { Some(1) } else { None } } }
fn h(v: &[i32]) -> i32 { cfg_if! { if #[cfg(windows)] { println!("w"); } else { println!("n"); } } v[0] }
fn main() { println!("{:?} {} {:?} {}", S::n(), f(), g(), h(&[4])); }
