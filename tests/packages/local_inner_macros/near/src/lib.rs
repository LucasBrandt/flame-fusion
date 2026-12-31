#[macro_export(local_inner_macros)]
macro_rules! assert_near {
    ($a:expr, $b:expr $(, $opt:ident = $val:expr)*) => { __assert_near!(near_eq, $a, $b $(, $opt = $val)*) };
}
#[doc(hidden)]
#[macro_export]
macro_rules! __assert_near {
    ($eq:ident, $a:expr, $b:expr) => {{ match (&($a), &($b)) { (a, b) => assert!($eq!(*a, *b), "{}!({}, {})", stringify!($eq), stringify!($a), stringify!($b)) } }};
    ($eq:ident, $a:expr, $b:expr, $($opt:ident = $val:expr),+) => {{ match (&($a), &($b)) { (a, b) => assert!($eq!(*a, *b, $($opt = $val),+), "{}!({}, {}, {})", stringify!($eq), stringify!($a), stringify!($b), stringify!($($opt = $val),+)) } }};
}
#[macro_export]
macro_rules! near_eq {
    ($a:expr, $b:expr $(, $opt:ident = $val:expr)*) => { $crate::Near::default()$(.$opt($val))*.eq($a, $b) };
}
#[derive(Default)]
pub struct Near { eps: f64 }
impl Near {
    pub fn epsilon(mut self, e: f64) -> Self { self.eps = e; self }
    pub fn eq(&self, a: f64, b: f64) -> bool { (a - b).abs() <= self.eps }
}
// What a local macro says of its calls, and who gets them.
#[macro_export]
macro_rules! text { ($($t:tt)*) => { stringify!($($t)*) } }
#[macro_export]
macro_rules! name { () => { "near's" } }
#[macro_export]
macro_rules! call { ($m:ident $($t:tt)*) => { $m!($($t)*) } }
#[macro_export]
macro_rules! item { ($n:ident) => { pub fn $n() -> &'static str { name!() } } }
#[macro_export]
macro_rules! two_items { ($m:ident $n:ident) => { $m!($n); } }
#[macro_export(local_inner_macros)]
macro_rules! says { () => { text!(name!() near_eq!(1.0, 2.0) vec![1]) } }
#[macro_export(local_inner_macros)]
macro_rules! theirs { ($m:ident) => { [name!(), $m!(), call!(name), call!($m), call!(call name)] } }
#[macro_export(local_inner_macros)]
macro_rules! makes { ($n:ident) => { two_items!(item $n); } }
#[macro_export(local_inner_macros)]
macro_rules! makes_macro { ($n:ident) => { #[allow(unused_macros)] macro_rules! $n { () => { name!() } } } }
#[macro_export]
macro_rules! thread_local { (static T: $($t:tt)*) => { std::thread_local! { static T: $($t)* } }; ($v:vis static $n:ident : $($t:tt)*) => { $v struct $n; impl $n { pub fn with(&self, f: fn(&str)) { f("near") } } } }
#[macro_export]
macro_rules! vec { ($($t:tt)*) => { "near's vec" } }
#[macro_export]
macro_rules! line { () => { "near's line" } }
#[macro_export]
macro_rules! assert_eq { ($($t:tt)*) => { "near's assert_eq" } }
#[macro_export(local_inner_macros)]
macro_rules! std_names { () => {{ thread_local! { static T: i32 = 3; } (T.with(|t| *t), vec![1], line!(), assert_eq!(1, 2)) }} }
#[macro_export(local_inner_macros)]
macro_rules! local_item { ($n:ident) => { thread_local! { pub static $n: i32 = 4; } } }
