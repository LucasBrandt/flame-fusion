use std::mem::size_of_val;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[allow(dead_code)] pub struct Loud(pub &'static str);
impl Loud { fn len(&self) -> usize { self.0.len() } fn nothing(&self) -> Option<&u8> { None } }
impl Drop for Loud { fn drop(&mut self) { println!("    drop {}", self.0); } }
pub trait Kind { fn kind(self) -> &'static str; }
impl Kind for u8 { fn kind(self) -> &'static str { "value" } }
impl<'a> Kind for &'a u8 { fn kind(self) -> &'static str { "reference" } }
fn kind<T: Kind>(x: T) -> &'static str { x.kind() }
fn said<R>(f: impl FnOnce() -> R) -> String {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(_) => "no panic".to_string(),
        Err(e) => match e.downcast::<String>() {
            Ok(s) => format!("String {}", s),
            Err(e) => match e.downcast::<&'static str>() { Ok(s) => format!("str {}", s), Err(_) => "other".to_string() },
        },
    }
}
macro_rules! tests { ($name:ident, $m:ident) => { mod $name {
    #![allow(warnings)]
    use super::{said, kind, Loud};
    use std::mem::size_of_val;
    struct X;
    $m::anon!(A, u8); impl A for X {}
    $m::anon_tt!(B, u8); impl B for X {}
    pub fn run() {
        println!("  {}", stringify!($m));
        println!("  {} {}", X::f_a(1), X::f_b(1));
        let p = ([1u8; 3], 2u8);
        println!("  caught {} body {} block {} tts {}", $m::caught!(p), $m::caught_body!({ let _x = p.1; }), $m::caught_block!({ let _x = p.1; }), $m::caught_tts!(let _x = p.1;));
        println!("  head {} move {} whole {}", $m::caught_head!(p, move ||), $m::caught_move!(p, move), $m::caught_whole!(move || { let _x = p.1; }));
        println!("  head2 {}", $m::caught_head2!(p, ||));
        println!("  each {} named {} args {}", $m::each!([1u8, 2]), $m::each_named!([1u8, 2], into_iter), $m::each_args!([1u8, 2], ()));
        let boxed = || -> Box<[u8]> { vec![1u8, 2].into_boxed_slice() };
        println!("  boxed {} {} {}", $m::each!(boxed()), $m::each_named!(boxed(), into_iter), $m::each_args!(boxed(), ()));
        println!("  tail {}", $m::tail!(Loud("temporary").len()));
        println!("  tail own {}", $m::tail_own!(1));
        println!("  block {}", $m::block_of!({ let _l = Loud("local"); Loud("temporary").len() }));
        println!("  braces {}", $m::braces!(Loud("temporary").len()));
        println!("  iflet"); $m::iflet!(Loud("temporary"));
        println!("  iflet else"); $m::iflet_else!(Loud("temporary"), { println!("    else"); });
        println!("  iflet if"); $m::iflet_if!(if Loud("temporary"));
        println!("  iflet tail"); $m::iflet_tail!(else { println!("    else"); });
        println!("  whole"); $m::whole!(if let Some(_) = Loud("temporary").nothing() { } else { println!("    else"); });
        println!("  frag {} {} pat {}", $m::frag!(_), $m::frag!(const {}), $m::frag_pat!(1 | 2));
        { $m::frag_def!($); println!("  frag def {} {}", kind_of!(_), kind_of!(const {})); }
        { $m::frag_def_kind!($ expr); println!("  frag def kind {} {}", kind_of_kind!(_), kind_of_kind!(const {})); }
        { $m::define!(p); println!("  define {}", inner_caught!()); }
        { $m::define_each!(); println!("  define each {}", inner_each!()); }
        println!("  global {} {} {} {}", $m::global!(), $m::global_use!(), $m::global_use_colons!(), $m::global_use_first!(thing));
        println!("  global tokens {}", $m::global_path!(::thing::whose));
        println!("  {}", said(|| $m::panics!()));
        println!("  {}", said(|| $m::asserts!(1 > 2)));
        println!("  {}", said(|| $m::unreaches!()));
        println!("  {}", said(|| $m::debug_asserts!()));
        println!("  {}", said(|| $m::core_panics!()));
        println!("  lit {}", said(|| $m::panics_lit!("{{}}")));
        println!("  tts {}", said(|| $m::panics_tt!("{{}}")));
        println!("  named {}", said(|| $m::panics_named!(panic)));
        println!("  tokens {}", said(|| $m::panics_bang!(std::panic!)));
        println!("  tokens {}", said(|| $m::panics_bang!(panic!)));
        { $m::define_panics!(); println!("  define {}", said(|| inner_panics!())); }
    }
} } }
tests!(with2015, m2015);
tests!(with2018, m2018);
tests!(with2021, m2021);
tests!(with2024, m2024);

pub fn run() {
    std::panic::set_hook(Box::new(|_| ()));
    with2015::run();
    with2018::run();
    with2021::run();
    with2024::run();
    let _ = std::panic::take_hook();
}
