include!("../../macros.rs");
#[macro_export] macro_rules! anon { ($n:ident, $t:ident) => { trait $n { fn f_a(_: $t) -> &'static str { "anon" } } } }
#[macro_export] macro_rules! anon_tt { ($n:ident, $t:tt) => { trait $n { fn f_b(_: $t) -> &'static str { "anon tt" } } } }
#[macro_export] macro_rules! t_ref { ($t:ident, $e:expr) => { { let x: &dyn $t = $e; x.shown() } } }
#[macro_export] macro_rules! t_box { ($t:ident, $e:expr) => { { let x: Box<dyn $t> = Box::new($e); x.shown() } } }
#[macro_export] macro_rules! t_own { ($e:expr) => { { let x: Box<dyn Shown> = Box::new($e); x.shown() } } }
