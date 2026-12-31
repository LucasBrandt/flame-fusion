#![allow(warnings)]
// The words async, await, dyn, try and gen as names, written the way this edition writes them.
pub struct Names { pub async: u8, pub await: u8, pub dyn: u8, pub try: u8, pub gen: u8 }
impl Names {
    pub fn async(&self) -> &'static str { "method async" }
    pub fn await(&self) -> &'static str { "method await" }
    pub fn dyn(&self) -> &'static str { "method dyn" }
    pub fn try(&self) -> &'static str { "method try" }
    pub fn gen(&self) -> &'static str { "method gen" }
}
pub fn names() -> Names { Names { async: 1, await: 2, dyn: 3, try: 4, gen: 5 } }
#[macro_export] macro_rules! fields { ($n:expr) => { (($n).async, ($n).await, $n.dyn, $n.try, $n.gen) } }
#[macro_export] macro_rules! methods { ($n:expr) => { [$n.async(), $n.await(), $n.dyn(), $n.try(), $n.gen()] } }
#[macro_export] macro_rules! locals { () => { { let async = 1; let await = 2; let dyn = 3; let try = 4; let gen = 5; async + 10 * await + 100 * dyn + 1000 * try + 10000 * gen } } }
#[macro_export] macro_rules! ops { () => { { let async = true; let b = false; let mut await = [1, 2]; await[1] += 1; let c = async || b; let d = async | b; let dyn = 7; let e = dyn < 9; let gen = 3; let try = gen * 2; (c, d, e, await, dyn * 2, gen - try) } } }
#[macro_export] macro_rules! items { ($m:ident) => { pub mod $m {
    pub mod async { pub fn await() -> &'static str { "async::await" } }
    pub mod dyn { pub fn try() -> &'static str { "dyn::try" } pub struct gen; impl gen { pub fn dyn() -> &'static str { "dyn::gen::dyn" } } }
    pub fn gen(async: u8) -> u8 { async + 1 }
    pub fn try(x: u8) -> u8 { x * 2 }
    #[derive(Debug, Clone, Default)] pub struct await { pub async: u8, pub dyn: u8, pub try: u8, pub gen: u8 }
    pub fn all() -> Vec<String> {
        vec![async::await().to_string(), dyn::try().to_string(), dyn::gen::dyn().to_string(), gen(1).to_string(), try(4).to_string(), format!("{:?}", await { async: 1, dyn: 2, try: 3, gen: 4 })]
    }
} } }
#[macro_export] macro_rules! shown { () => { [stringify!(async), stringify!(await), stringify!(dyn), stringify!(try), stringify!(gen), stringify!(x.await + async)] } }
#[macro_export] macro_rules! word {
    (async) => { "async" }; (await) => { "await" }; (dyn) => { "dyn" }; (try) => { "try" }; (gen) => { "gen" };
    ($i:ident) => { concat!("ident ", stringify!($i)) }; ($($t:tt)*) => { "tokens" }
}
#[macro_export] macro_rules! kind {
    ($e:expr) => { concat!("expr ", stringify!($e)) }; ($($t:tt)*) => { concat!("tokens ", stringify!($($t)*)) }
}
#[macro_export] macro_rules! kind_ty { ($e:ty) => { concat!("type ", stringify!($e)) }; ($($t:tt)*) => { concat!("tokens ", stringify!($($t)*)) } }
#[macro_export] macro_rules! kind_pat { ($e:pat) => { concat!("pat ", stringify!($e)) }; ($($t:tt)*) => { concat!("tokens ", stringify!($($t)*)) } }
#[macro_export] macro_rules! kind_path { ($e:path) => { concat!("path ", stringify!($e)) }; ($($t:tt)*) => { concat!("tokens ", stringify!($($t)*)) } }
#[macro_export] macro_rules! mine { ($c:ident $m:ident) => { [$c::$m!(async), $c::$m!(await), $c::$m!(dyn), $c::$m!(try), $c::$m!(gen), $c::$m!(dyn::try)] } }
#[macro_export] macro_rules! failed { () => { { let async = [1u8]; let dyn = 3; assert!(async.len() > dyn) } } }
#[macro_export] macro_rules! failed_with { ($e:expr) => { { let dyn = 3; assert!($e > dyn) } } }
#[macro_export] macro_rules! place { () => { { mod async { pub mod gen { pub fn at() -> &'static str { module_path!() } pub struct try; } } (async::gen::at(), std::any::type_name::<async::gen::try>()) } } }
#[macro_export] macro_rules! get { ($n:expr, $f:ident) => { $n.$f } }
#[macro_export] macro_rules! get_tt { ($n:expr, $($f:tt)*) => { $n.$($f)* } }
#[macro_export] macro_rules! labels { () => { { let mut n = 0; 'a: loop { n += 1; loop { if n > 3 { break 'a; } continue 'a; } } n } } }
include!("../../old_words.rs");
