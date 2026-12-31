#![allow(warnings)]
// The words r#async, r#await, r#dyn, r#try and r#gen as names, written the way this edition writes them.
pub struct Names { pub r#async: u8, pub r#await: u8, pub r#dyn: u8, pub r#try: u8, pub r#gen: u8 }
impl Names {
    pub fn r#async(&self) -> &'static str { "method async" }
    pub fn r#await(&self) -> &'static str { "method await" }
    pub fn r#dyn(&self) -> &'static str { "method dyn" }
    pub fn r#try(&self) -> &'static str { "method try" }
    pub fn r#gen(&self) -> &'static str { "method gen" }
}
pub fn names() -> Names { Names { r#async: 1, r#await: 2, r#dyn: 3, r#try: 4, r#gen: 5 } }
#[macro_export] macro_rules! fields { ($n:expr) => { (($n).r#async, ($n).r#await, $n.r#dyn, $n.r#try, $n.r#gen) } }
#[macro_export] macro_rules! methods { ($n:expr) => { [$n.r#async(), $n.r#await(), $n.r#dyn(), $n.r#try(), $n.r#gen()] } }
#[macro_export] macro_rules! locals { () => { { let r#async = 1; let r#await = 2; let r#dyn = 3; let r#try = 4; let r#gen = 5; r#async + 10 * r#await + 100 * r#dyn + 1000 * r#try + 10000 * r#gen } } }
#[macro_export] macro_rules! ops { () => { { let r#async = true; let b = false; let mut r#await = [1, 2]; r#await[1] += 1; let c = r#async || b; let d = r#async | b; let r#dyn = 7; let e = r#dyn < 9; let r#gen = 3; let r#try = r#gen * 2; (c, d, e, r#await, r#dyn * 2, r#gen - r#try) } } }
#[macro_export] macro_rules! items { ($m:ident) => { pub mod $m {
    pub mod r#async { pub fn r#await() -> &'static str { "async::await" } }
    pub mod r#dyn { pub fn r#try() -> &'static str { "dyn::try" } pub struct r#gen; impl r#gen { pub fn r#dyn() -> &'static str { "dyn::gen::dyn" } } }
    pub fn r#gen(r#async: u8) -> u8 { r#async + 1 }
    pub fn r#try(x: u8) -> u8 { x * 2 }
    #[derive(Debug, Clone, Default)] pub struct r#await { pub r#async: u8, pub r#dyn: u8, pub r#try: u8, pub r#gen: u8 }
    pub fn all() -> Vec<String> {
        vec![r#async::r#await().to_string(), r#dyn::r#try().to_string(), r#dyn::r#gen::r#dyn().to_string(), r#gen(1).to_string(), r#try(4).to_string(), format!("{:?}", r#await { r#async: 1, r#dyn: 2, r#try: 3, r#gen: 4 })]
    }
} } }
#[macro_export] macro_rules! shown { () => { [stringify!(r#async), stringify!(r#await), stringify!(r#dyn), stringify!(r#try), stringify!(r#gen), stringify!(x.r#await + r#async)] } }
#[macro_export] macro_rules! word {
    (r#async) => { "async" }; (r#await) => { "await" }; (r#dyn) => { "dyn" }; (r#try) => { "try" }; (r#gen) => { "gen" };
    ($i:ident) => { concat!("ident ", stringify!($i)) }; ($($t:tt)*) => { "tokens" }
}
#[macro_export] macro_rules! kind {
    ($e:expr) => { concat!("expr ", stringify!($e)) }; ($($t:tt)*) => { concat!("tokens ", stringify!($($t)*)) }
}
#[macro_export] macro_rules! kind_ty { ($e:ty) => { concat!("type ", stringify!($e)) }; ($($t:tt)*) => { concat!("tokens ", stringify!($($t)*)) } }
#[macro_export] macro_rules! kind_pat { ($e:pat) => { concat!("pat ", stringify!($e)) }; ($($t:tt)*) => { concat!("tokens ", stringify!($($t)*)) } }
#[macro_export] macro_rules! kind_path { ($e:path) => { concat!("path ", stringify!($e)) }; ($($t:tt)*) => { concat!("tokens ", stringify!($($t)*)) } }
#[macro_export] macro_rules! mine { ($c:ident $m:ident) => { [$c::$m!(r#async), $c::$m!(r#await), $c::$m!(r#dyn), $c::$m!(r#try), $c::$m!(r#gen), $c::$m!(r#dyn::r#try)] } }
#[macro_export] macro_rules! failed { () => { { let r#async = [1u8]; let r#dyn = 3; assert!(r#async.len() > r#dyn) } } }
#[macro_export] macro_rules! failed_with { ($e:expr) => { { let r#dyn = 3; assert!($e > r#dyn) } } }
#[macro_export] macro_rules! place { () => { { mod r#async { pub mod r#gen { pub fn at() -> &'static str { module_path!() } pub struct r#try; } } (r#async::r#gen::at(), std::any::type_name::<r#async::r#gen::r#try>()) } } }
#[macro_export] macro_rules! get { ($n:expr, $f:ident) => { $n.$f } }
#[macro_export] macro_rules! get_tt { ($n:expr, $($f:tt)*) => { $n.$($f)* } }
#[macro_export] macro_rules! labels { () => { { let mut n = 0; 'a: loop { n += 1; loop { if n > 3 { break 'a; } continue 'a; } } n } } }
